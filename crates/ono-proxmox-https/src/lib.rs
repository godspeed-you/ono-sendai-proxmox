//! The `https-api` backend (ADR-0006, ADR-0008, ADR-0019; SPEC F03, F08, F10).
//!
//! TLS and HTTP/1.1 run here, over a byte transport the embedding provides — the KUANG/11
//! brokered `network.connect` connection in the component, a plain TCP socket in tests. The
//! transport decides *where* bytes may go (host-enforced in the component); everything here is
//! plugin-enforced: certificate and host-name verification against the instance CA only,
//! GET-only to the route allowlist, no redirects, no request before the handshake completes,
//! response and time ceilings, at most one retry.

use std::sync::Arc;
use std::time::{Duration, Instant};

use ono_provider_proxmox::config::{Backend as BackendKind, Endpoint};
use ono_provider_proxmox::http::{self, HttpError};
use ono_provider_proxmox::route::Route;
use ono_provider_proxmox::service::{Backend, ReadError, Unavailable};
use ono_provider_proxmox::token::Token;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName};

/// How long one `recv` waits before the loop re-checks cancellation and deadlines.
pub const POLL: Duration = Duration::from_millis(200);

/// Time ceilings (SPEC F10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// One request, connect to complete body.
    pub request: Duration,
    /// The whole invocation, across every request and retry.
    pub invocation: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            request: Duration::from_secs(15),
            invocation: Duration::from_secs(30),
        }
    }
}

/// What one `recv` produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recv {
    Data(Vec<u8>),
    /// Nothing arrived within the wait.
    Pending,
    /// The peer closed the connection.
    Eof,
}

/// Why a connection could not be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectError<E> {
    /// The endpoint did not answer or refused.
    Unreachable,
    /// The host refused (no grant, scope violation, …); passed through unchanged.
    Host(E),
}

/// Why sending or receiving failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IoError<E> {
    /// The connection is gone.
    Closed,
    /// Any other host answer; passed through unchanged.
    Host(E),
}

/// A byte transport to exactly one destination per connection.
pub trait Transport {
    type Error;
    type Conn: Copy;
    /// # Errors
    /// [`ConnectError`].
    fn connect(&mut self, host: &str, port: u16) -> Result<Self::Conn, ConnectError<Self::Error>>;
    /// # Errors
    /// [`IoError`].
    fn send(&mut self, conn: Self::Conn, bytes: &[u8]) -> Result<(), IoError<Self::Error>>;
    /// # Errors
    /// [`IoError`].
    fn recv(&mut self, conn: Self::Conn, wait: Duration) -> Result<Recv, IoError<Self::Error>>;
    /// Releases the connection. Implementations must not close a connection the host already
    /// completed (core C-13).
    fn close(&mut self, conn: Self::Conn);
    /// Whether the invocation was cancelled.
    fn cancelled(&mut self) -> bool;
}

/// Why the CA file is unusable (no insecure mode exists, ADR-0008).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TlsConfigError {
    NotPem,
    NoCertificate,
    Rejected,
    Protocol,
}

impl std::fmt::Display for TlsConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NotPem => "CA file is not PEM",
            Self::NoCertificate => "CA file holds no certificate; there is no insecure mode",
            Self::Rejected => "CA file holds a certificate that cannot be used as a trust anchor",
            Self::Protocol => "TLS configuration failed",
        })
    }
}

/// A client configuration that trusts exactly the certificates of `ca_pem` (ADR-0008, ADR-0019).
///
/// # Errors
/// [`TlsConfigError`].
pub fn client_config(ca_pem: &[u8]) -> Result<Arc<rustls::ClientConfig>, TlsConfigError> {
    let mut roots = rustls::RootCertStore::empty();
    for certificate in CertificateDer::pem_slice_iter(ca_pem) {
        let certificate = certificate.map_err(|_| TlsConfigError::NotPem)?;
        roots
            .add(certificate)
            .map_err(|_| TlsConfigError::Rejected)?;
    }
    if roots.is_empty() {
        return Err(TlsConfigError::NoCertificate);
    }
    // ADR-0019: ring is the provider; its "no post-quantum key exchange" deprecation is accepted.
    #[allow(
        deprecated,
        reason = "ADR-0019 accepts ring's missing post-quantum key exchange"
    )]
    let provider = rustls::crypto::ring::default_provider();
    let config = rustls::ClientConfig::builder_with_provider(Arc::new(provider))
        .with_safe_default_protocol_versions()
        .map_err(|_| TlsConfigError::Protocol)?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(Arc::new(config))
}

/// The backend for one invocation.
pub struct HttpsBackend<T: Transport> {
    transport: T,
    endpoint: Endpoint,
    tls: Arc<rustls::ClientConfig>,
    token: Token,
    limits: Limits,
    started: Instant,
    retry_available: bool,
    requests: u32,
}

impl<T: Transport> HttpsBackend<T> {
    #[must_use]
    pub fn new(
        transport: T,
        endpoint: Endpoint,
        tls: Arc<rustls::ClientConfig>,
        token: Token,
        limits: Limits,
    ) -> Self {
        Self {
            transport,
            endpoint,
            tls,
            token,
            limits,
            started: Instant::now(),
            retry_available: true,
            requests: 0,
        }
    }

    /// Requests sent so far (each connection carries one).
    #[must_use]
    pub const fn requests(&self) -> u32 {
        self.requests
    }

    /// Gives the transport back, e.g. to inspect it in tests.
    pub fn into_transport(self) -> T {
        self.transport
    }

    fn remaining(&self) -> Duration {
        self.limits
            .invocation
            .saturating_sub(self.started.elapsed())
    }

    fn exchange(&mut self, route: Route) -> Result<http::Response, ReadError<T::Error>> {
        if self.remaining().is_zero() {
            return Err(ReadError::Timeout);
        }
        let deadline = Instant::now() + self.limits.request.min(self.remaining());
        let server_name = ServerName::try_from(self.endpoint.host.clone()).map_err(|_| {
            ReadError::Unavailable(
                Unavailable::Tls,
                "endpoint host is not a valid TLS server name",
            )
        })?;
        let mut tls = rustls::ClientConnection::new(Arc::clone(&self.tls), server_name)
            .map_err(|_| ReadError::Unavailable(Unavailable::Tls, "TLS client could not start"))?;
        let conn = match self
            .transport
            .connect(&self.endpoint.host, self.endpoint.port)
        {
            Ok(conn) => conn,
            Err(ConnectError::Unreachable) => {
                return Err(ReadError::Unavailable(
                    Unavailable::Unreachable,
                    "endpoint not reachable",
                ));
            }
            Err(ConnectError::Host(error)) => return Err(ReadError::Host(error)),
        };
        self.requests += 1;
        let result = self.drive(conn, &mut tls, route, deadline);
        self.transport.close(conn);
        result
    }

    fn drive(
        &mut self,
        conn: T::Conn,
        tls: &mut rustls::ClientConnection,
        route: Route,
        deadline: Instant,
    ) -> Result<http::Response, ReadError<T::Error>> {
        use std::io::Write;
        let mut sent = false;
        let mut eof = false;
        let mut plaintext = Vec::new();
        loop {
            if self.transport.cancelled() {
                return Err(ReadError::Cancelled);
            }
            if Instant::now() >= deadline {
                return Err(ReadError::Timeout);
            }
            // The request is written only after the handshake — and with it certificate and
            // host-name verification — has completed.
            if !sent && !tls.is_handshaking() {
                let request = http::build_get(&self.endpoint.authority(), route, &self.token);
                tls.writer()
                    .write_all(&request)
                    .map_err(|_| ReadError::Unavailable(Unavailable::Tls, "TLS write failed"))?;
                sent = true;
            }
            while tls.wants_write() {
                let mut out = Vec::new();
                tls.write_tls(&mut out)
                    .map_err(|_| ReadError::Unavailable(Unavailable::Tls, "TLS write failed"))?;
                self.transport.send(conn, &out).map_err(io_error)?;
            }
            if (sent && !plaintext.is_empty()) || eof {
                match http::parse_response(&plaintext, eof) {
                    Ok(response) => return Ok(response),
                    Err(HttpError::Incomplete) => {}
                    Err(HttpError::TooLarge) => {
                        return Err(ReadError::Malformed("answer exceeds 16 MiB"));
                    }
                    Err(HttpError::Malformed(reason)) => {
                        if !sent {
                            return Err(ReadError::Unavailable(
                                Unavailable::Tls,
                                "connection closed before the TLS handshake completed",
                            ));
                        }
                        return Err(ReadError::Malformed(reason));
                    }
                }
                if eof {
                    return Err(ReadError::Malformed(
                        "connection closed before the answer ended",
                    ));
                }
            }
            let wait = POLL.min(deadline.saturating_duration_since(Instant::now()));
            match self.transport.recv(conn, wait).map_err(io_error)? {
                Recv::Pending => {}
                Recv::Eof => {
                    eof = true;
                    tls.read_tls(&mut &[][..])
                        .map_err(|_| ReadError::Unavailable(Unavailable::Tls, "TLS read failed"))?;
                    tls.process_new_packets().map_err(tls_error)?;
                    drain(tls, &mut plaintext);
                }
                Recv::Data(bytes) => {
                    let mut slice = bytes.as_slice();
                    while !slice.is_empty() {
                        tls.read_tls(&mut slice).map_err(|_| {
                            ReadError::Unavailable(Unavailable::Tls, "TLS read failed")
                        })?;
                        tls.process_new_packets().map_err(tls_error)?;
                        drain(tls, &mut plaintext);
                        if plaintext.len() > http::MAX_BODY_BYTES + http::MAX_HEADER_BYTES {
                            return Err(ReadError::Malformed("answer exceeds 16 MiB"));
                        }
                    }
                }
            }
        }
    }
}

fn drain(tls: &mut rustls::ClientConnection, plaintext: &mut Vec<u8>) {
    use std::io::Read;
    let mut buffer = [0u8; 16 * 1024];
    loop {
        match tls.reader().read(&mut buffer) {
            Ok(0) | Err(_) => return,
            Ok(n) => plaintext.extend_from_slice(&buffer[..n]),
        }
    }
}

fn io_error<E>(error: IoError<E>) -> ReadError<E> {
    match error {
        IoError::Closed => ReadError::Unavailable(
            Unavailable::Unreachable,
            "connection closed by the endpoint",
        ),
        IoError::Host(error) => ReadError::Host(error),
    }
}

/// TLS failures as fixed strings: certificate contents are provider data and are not echoed.
fn tls_error<E>(error: rustls::Error) -> ReadError<E> {
    use rustls::{CertificateError, Error};
    let detail = match error {
        Error::InvalidCertificate(CertificateError::UnknownIssuer) => {
            "certificate is not issued by the configured CA"
        }
        Error::InvalidCertificate(
            CertificateError::NotValidForName | CertificateError::NotValidForNameContext { .. },
        ) => "certificate is not valid for the endpoint host name",
        Error::InvalidCertificate(
            CertificateError::Expired | CertificateError::ExpiredContext { .. },
        ) => "certificate has expired",
        Error::InvalidCertificate(
            CertificateError::NotValidYet | CertificateError::NotValidYetContext { .. },
        ) => "certificate is not valid yet",
        Error::InvalidCertificate(_) => "certificate rejected",
        Error::InvalidMessage(_)
        | Error::InappropriateMessage { .. }
        | Error::InappropriateHandshakeMessage { .. } => {
            "peer does not speak TLS correctly (plaintext or wrong protocol?)"
        }
        Error::AlertReceived(_) => "peer sent a TLS alert",
        _ => "TLS handshake failed",
    };
    ReadError::Unavailable(Unavailable::Tls, detail)
}

impl<T: Transport> Backend for HttpsBackend<T> {
    type HostError = T::Error;

    fn kind(&self) -> BackendKind {
        BackendKind::HttpsApi
    }

    fn read(&mut self, route: Route) -> Result<Vec<u8>, ReadError<T::Error>> {
        loop {
            let error = match self.exchange(route) {
                Ok(response) => match response.status {
                    200..=299 => return Ok(response.body),
                    401 => ReadError::Unauthenticated,
                    403 => ReadError::Denied,
                    404 => ReadError::NotFound,
                    429 => {
                        let wait = response
                            .retry_after
                            .map(Duration::from_secs)
                            .unwrap_or(Duration::from_secs(1));
                        if self.retry_available
                            && wait + Duration::from_secs(1) < self.remaining()
                            && self.pause(wait)
                        {
                            self.retry_available = false;
                            continue;
                        }
                        ReadError::RateLimited
                    }
                    300..=399 => {
                        ReadError::Unavailable(Unavailable::Redirect, "redirect not followed")
                    }
                    500..=599 => ReadError::Unavailable(Unavailable::Server, "server error"),
                    _ => ReadError::Malformed("unexpected HTTP status"),
                },
                Err(error) => error,
            };
            let retryable = matches!(
                error,
                ReadError::Unavailable(Unavailable::Unreachable | Unavailable::Server, _)
            );
            if retryable && self.retry_available && !self.remaining().is_zero() {
                self.retry_available = false;
                continue;
            }
            return Err(error);
        }
    }
}

impl<T: Transport> HttpsBackend<T> {
    /// Waits `wait`, checking cancellation; false when cancelled.
    fn pause(&mut self, wait: Duration) -> bool {
        let until = Instant::now() + wait;
        while Instant::now() < until {
            if self.transport.cancelled() {
                return false;
            }
            std::thread::sleep(POLL.min(until.saturating_duration_since(Instant::now())));
        }
        true
    }
}
