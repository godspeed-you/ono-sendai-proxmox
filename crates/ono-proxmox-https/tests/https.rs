//! Deterministic tier 2 tests of the https-api backend over real local TCP and TLS (SPEC F03,
//! F08, F10, F12). The peer is a local test server, not Proxmox.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "tests state their preconditions loudly"
)]
#![allow(
    deprecated,
    reason = "ADR-0019: the ring provider is accepted; the test server uses it too"
)]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ono_provider_proxmox::config::Endpoint;
use ono_provider_proxmox::route::Route;
use ono_provider_proxmox::service::{Backend, ReadError, Unavailable};
use ono_provider_proxmox::token::Token;
use ono_proxmox_https::{
    ConnectError, HttpsBackend, IoError, Limits, Recv, Transport, client_config,
};

// --- PKI ------------------------------------------------------------------------------------

struct Pki {
    ca_pem: String,
    other_ca_pem: String,
    leaf: (Vec<u8>, Vec<u8>),
    wrong_name: (Vec<u8>, Vec<u8>),
}

fn ca(name: &str) -> (rcgen::Certificate, rcgen::KeyPair) {
    let key = rcgen::KeyPair::generate().unwrap();
    let mut params = rcgen::CertificateParams::new(Vec::<String>::new()).unwrap();
    params
        .distinguished_name
        .push(rcgen::DnType::CommonName, name);
    params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
    (params.self_signed(&key).unwrap(), key)
}

fn leaf(
    name: &str,
    issuer: &rcgen::Certificate,
    issuer_key: &rcgen::KeyPair,
) -> (Vec<u8>, Vec<u8>) {
    let key = rcgen::KeyPair::generate().unwrap();
    let params = rcgen::CertificateParams::new(vec![name.to_owned()]).unwrap();
    let cert = params.signed_by(&key, issuer, issuer_key).unwrap();
    (cert.der().to_vec(), key.serialize_der())
}

fn pki() -> Pki {
    let (ca_cert, ca_key) = ca("test-ca");
    let (other, _) = ca("other-ca");
    Pki {
        ca_pem: ca_cert.pem(),
        other_ca_pem: other.pem(),
        leaf: leaf("localhost", &ca_cert, &ca_key),
        wrong_name: leaf("wrong-name.test", &ca_cert, &ca_key),
    }
}

// --- test server ----------------------------------------------------------------------------

#[derive(Clone)]
enum Reply {
    Raw(Vec<u8>),
    Silent,
}

fn reply(status: &str, extra: &str, body: &str) -> Reply {
    Reply::Raw(
        format!(
            "HTTP/1.1 {status}\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .into_bytes(),
    )
}

struct Server {
    port: u16,
    requests: Arc<Mutex<Vec<String>>>,
}

/// TLS server answering successive connections with `replies` (the last repeats).
fn tls_server(cert: (Vec<u8>, Vec<u8>), replies: Vec<Reply>) -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&requests);
    let config = Arc::new(
        rustls::ServerConfig::builder_with_provider(Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![cert.0.into()],
            rustls::pki_types::PrivateKeyDer::Pkcs8(cert.1.into()),
        )
        .unwrap(),
    );
    std::thread::spawn(move || {
        for (index, stream) in listener.incoming().enumerate() {
            let Ok(stream) = stream else { return };
            let reply = replies[index.min(replies.len() - 1)].clone();
            let seen = Arc::clone(&seen);
            let config = Arc::clone(&config);
            std::thread::spawn(move || {
                let stream = stream;
                stream.set_read_timeout(Some(Duration::from_secs(10))).ok();
                let Ok(conn) = rustls::ServerConnection::new(config) else {
                    return;
                };
                let mut tls = rustls::StreamOwned::new(conn, stream);
                let mut request = Vec::new();
                let mut buffer = [0u8; 4096];
                while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                    match tls.read(&mut buffer) {
                        Ok(0) | Err(_) => return,
                        Ok(n) => request.extend_from_slice(&buffer[..n]),
                    }
                }
                seen.lock()
                    .unwrap()
                    .push(String::from_utf8_lossy(&request).into_owned());
                match reply {
                    Reply::Raw(bytes) => {
                        let _ = tls.write_all(&bytes);
                        tls.conn.send_close_notify();
                        let _ = tls.flush();
                    }
                    Reply::Silent => std::thread::sleep(Duration::from_secs(20)),
                }
            });
        }
    });
    Server { port, requests }
}

/// A plaintext or silent TCP peer.
fn raw_server(silent: bool) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            std::thread::spawn(move || {
                if silent {
                    std::thread::sleep(Duration::from_secs(20));
                } else {
                    let mut buffer = [0u8; 4096];
                    let _ = stream.read(&mut buffer);
                    let _ = stream
                        .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 11\r\n\r\n{\"data\":[]}");
                }
            });
        }
    });
    port
}

// --- transport over std TCP ---------------------------------------------------------------------

#[derive(Default)]
struct Tcp {
    streams: Vec<Option<TcpStream>>,
    connects: u32,
    cancel: Option<Arc<AtomicBool>>,
}

impl Transport for Tcp {
    type Error = ();
    type Conn = usize;
    fn connect(&mut self, host: &str, port: u16) -> Result<usize, ConnectError<()>> {
        self.connects += 1;
        let stream = TcpStream::connect((host, port)).map_err(|_| ConnectError::Unreachable)?;
        self.streams.push(Some(stream));
        Ok(self.streams.len() - 1)
    }
    fn send(&mut self, conn: usize, bytes: &[u8]) -> Result<(), IoError<()>> {
        self.streams[conn]
            .as_mut()
            .ok_or(IoError::Closed)?
            .write_all(bytes)
            .map_err(|_| IoError::Closed)
    }
    fn recv(&mut self, conn: usize, wait: Duration) -> Result<Recv, IoError<()>> {
        let stream = self.streams[conn].as_mut().ok_or(IoError::Closed)?;
        stream
            .set_read_timeout(Some(wait.max(Duration::from_millis(1))))
            .ok();
        let mut buffer = vec![0u8; 16 * 1024];
        match stream.read(&mut buffer) {
            Ok(0) => Ok(Recv::Eof),
            Ok(n) => Ok(Recv::Data(buffer[..n].to_vec())),
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                Ok(Recv::Pending)
            }
            Err(_) => Err(IoError::Closed),
        }
    }
    fn close(&mut self, conn: usize) {
        self.streams[conn] = None;
    }
    fn cancelled(&mut self) -> bool {
        self.cancel
            .as_ref()
            .is_some_and(|flag| flag.load(Ordering::SeqCst))
    }
}

const TOKEN: &str = "ono-ro@pve!t=CANARY-secret-value";

fn backend(port: u16, ca_pem: &str, limits: Limits) -> HttpsBackend<Tcp> {
    HttpsBackend::new(
        Tcp::default(),
        Endpoint {
            host: "localhost".into(),
            port,
        },
        client_config(ca_pem.as_bytes()).unwrap(),
        Token::parse(TOKEN.as_bytes()).unwrap(),
        limits,
    )
}

const OK: &str = "{\"data\":{\"version\":\"9.1.2\"}}";

// --- tests ----------------------------------------------------------------------------------

#[test]
fn reads_an_allowlisted_route_with_get_and_the_token() {
    let p = pki();
    let server = tls_server(p.leaf.clone(), vec![reply("200 OK", "", OK)]);
    let mut b = backend(server.port, &p.ca_pem, Limits::default());
    assert_eq!(b.read(Route::Version).unwrap(), OK.as_bytes());
    let requests = server.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 1);
    assert!(
        requests[0].starts_with("GET /api2/json/version HTTP/1.1\r\n"),
        "{}",
        requests[0]
    );
    assert!(requests[0].contains(&format!("Authorization: PVEAPIToken={TOKEN}\r\n")));
}

#[test]
fn chunked_answers_are_read() {
    let p = pki();
    let chunked = Reply::Raw(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n4\r\n{\"da\r\n9\r\nta\":null}\r\n0\r\n\r\n".to_vec());
    let server = tls_server(p.leaf.clone(), vec![chunked]);
    assert_eq!(
        backend(server.port, &p.ca_pem, Limits::default())
            .read(Route::Nodes)
            .unwrap(),
        b"{\"data\":null}"
    );
}

#[test]
fn untrusted_issuer_is_refused_before_any_request() {
    let p = pki();
    let server = tls_server(p.leaf.clone(), vec![reply("200 OK", "", OK)]);
    let error = backend(server.port, &p.other_ca_pem, Limits::default())
        .read(Route::Version)
        .unwrap_err();
    assert_eq!(
        error,
        ReadError::Unavailable(
            Unavailable::Tls,
            "certificate is not issued by the configured CA"
        )
    );
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        server.requests.lock().unwrap().is_empty(),
        "no HTTP request before verification"
    );
}

#[test]
fn wrong_host_name_is_refused_before_any_request() {
    let p = pki();
    let server = tls_server(p.wrong_name.clone(), vec![reply("200 OK", "", OK)]);
    let error = backend(server.port, &p.ca_pem, Limits::default())
        .read(Route::Version)
        .unwrap_err();
    assert_eq!(
        error,
        ReadError::Unavailable(
            Unavailable::Tls,
            "certificate is not valid for the endpoint host name"
        )
    );
    assert!(server.requests.lock().unwrap().is_empty());
}

#[test]
fn plaintext_peer_is_refused_without_http_fallback() {
    let p = pki();
    let port = raw_server(false);
    let error = backend(port, &p.ca_pem, Limits::default())
        .read(Route::Version)
        .unwrap_err();
    assert!(
        matches!(error, ReadError::Unavailable(Unavailable::Tls, _)),
        "{error:?}"
    );
}

#[test]
fn http_status_codes_are_classified_and_not_retried_when_final() {
    let p = pki();
    for (status, expected) in [
        ("401 Unauthorized", ReadError::Unauthenticated),
        ("403 Forbidden", ReadError::Denied),
        ("404 Not Found", ReadError::NotFound),
        (
            "302 Found",
            ReadError::Unavailable(Unavailable::Redirect, "redirect not followed"),
        ),
        (
            "400 Bad Request",
            ReadError::Malformed("unexpected HTTP status"),
        ),
    ] {
        let server = tls_server(
            p.leaf.clone(),
            vec![reply(status, "Location: https://elsewhere.test/\r\n", "")],
        );
        let mut b = backend(server.port, &p.ca_pem, Limits::default());
        assert_eq!(b.read(Route::Version).unwrap_err(), expected, "{status}");
        assert_eq!(b.requests(), 1, "{status} is not retried");
    }
}

#[test]
fn server_errors_are_retried_once() {
    let p = pki();
    let server = tls_server(
        p.leaf.clone(),
        vec![reply("503 Unavailable", "", ""), reply("200 OK", "", OK)],
    );
    let mut b = backend(server.port, &p.ca_pem, Limits::default());
    assert_eq!(b.read(Route::Version).unwrap(), OK.as_bytes());
    assert_eq!(b.requests(), 2);
    let failing = tls_server(p.leaf.clone(), vec![reply("500 Error", "", "")]);
    let mut b = backend(failing.port, &p.ca_pem, Limits::default());
    assert_eq!(
        b.read(Route::Version).unwrap_err(),
        ReadError::Unavailable(Unavailable::Server, "server error")
    );
    assert_eq!(b.requests(), 2, "exactly one retry");
}

#[test]
fn rate_limits_honour_retry_after_once() {
    let p = pki();
    let server = tls_server(
        p.leaf.clone(),
        vec![
            reply("429 Too Many Requests", "Retry-After: 1\r\n", ""),
            reply("200 OK", "", OK),
        ],
    );
    let mut b = backend(server.port, &p.ca_pem, Limits::default());
    let started = Instant::now();
    assert_eq!(b.read(Route::Version).unwrap(), OK.as_bytes());
    assert!(started.elapsed() >= Duration::from_secs(1));
    let always = tls_server(
        p.leaf.clone(),
        vec![reply("429 Too Many Requests", "Retry-After: 1\r\n", "")],
    );
    let mut b = backend(always.port, &p.ca_pem, Limits::default());
    assert_eq!(b.read(Route::Version).unwrap_err(), ReadError::RateLimited);
    assert_eq!(b.requests(), 2);
    let too_long = tls_server(
        p.leaf.clone(),
        vec![reply("429 Too Many Requests", "Retry-After: 120\r\n", "")],
    );
    let mut b = backend(too_long.port, &p.ca_pem, Limits::default());
    assert_eq!(b.read(Route::Version).unwrap_err(), ReadError::RateLimited);
    assert_eq!(
        b.requests(),
        1,
        "a Retry-After beyond the deadline is not waited for"
    );
}

#[test]
fn unreachable_endpoints_are_retried_once() {
    let p = pki();
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let mut b = backend(port, &p.ca_pem, Limits::default());
    assert!(matches!(
        b.read(Route::Version).unwrap_err(),
        ReadError::Unavailable(Unavailable::Unreachable, _)
    ));
    assert_eq!(b.into_transport().connects, 2);
}

#[test]
fn oversized_answers_are_refused() {
    let p = pki();
    let big = Reply::Raw(
        format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n",
            17 * 1024 * 1024
        )
        .into_bytes(),
    );
    let server = tls_server(p.leaf.clone(), vec![big]);
    assert_eq!(
        backend(server.port, &p.ca_pem, Limits::default())
            .read(Route::Version)
            .unwrap_err(),
        ReadError::Malformed("answer exceeds 16 MiB")
    );
}

#[test]
fn silent_peers_hit_the_request_deadline() {
    let p = pki();
    let server = tls_server(p.leaf.clone(), vec![Reply::Silent]);
    let limits = Limits {
        request: Duration::from_millis(800),
        invocation: Duration::from_secs(5),
    };
    let started = Instant::now();
    assert_eq!(
        backend(server.port, &p.ca_pem, limits)
            .read(Route::Version)
            .unwrap_err(),
        ReadError::Timeout
    );
    assert!(
        started.elapsed() < Duration::from_millis(800 * 2 + 500),
        "{:?}",
        started.elapsed()
    );
    let tcp_silent = raw_server(true);
    let started = Instant::now();
    assert_eq!(
        backend(tcp_silent, &p.ca_pem, limits)
            .read(Route::Version)
            .unwrap_err(),
        ReadError::Timeout
    );
    assert!(started.elapsed() < Duration::from_secs(2));
}

#[test]
fn cancellation_stops_within_one_second() {
    let p = pki();
    let server = tls_server(p.leaf.clone(), vec![Reply::Silent]);
    let flag = Arc::new(AtomicBool::new(false));
    let mut b = HttpsBackend::new(
        Tcp {
            cancel: Some(Arc::clone(&flag)),
            ..Tcp::default()
        },
        Endpoint {
            host: "localhost".into(),
            port: server.port,
        },
        client_config(p.ca_pem.as_bytes()).unwrap(),
        Token::parse(TOKEN.as_bytes()).unwrap(),
        Limits::default(),
    );
    let setter = Arc::clone(&flag);
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(500));
        setter.store(true, Ordering::SeqCst);
    });
    let started = Instant::now();
    assert_eq!(b.read(Route::Version).unwrap_err(), ReadError::Cancelled);
    let after_cancel = started.elapsed().saturating_sub(Duration::from_millis(500));
    assert!(
        after_cancel < Duration::from_secs(1),
        "cancel took {after_cancel:?}"
    );
    assert_eq!(b.requests(), 1, "no further request after cancellation");
}

#[test]
fn invocation_deadline_bounds_every_request() {
    let p = pki();
    let server = tls_server(p.leaf.clone(), vec![Reply::Silent]);
    let limits = Limits {
        request: Duration::from_secs(15),
        invocation: Duration::from_millis(600),
    };
    let started = Instant::now();
    assert_eq!(
        backend(server.port, &p.ca_pem, limits)
            .read(Route::Version)
            .unwrap_err(),
        ReadError::Timeout
    );
    assert!(started.elapsed() < Duration::from_millis(1500));
}

#[test]
fn ca_files_without_certificates_are_refused() {
    assert!(client_config(b"").is_err());
    assert!(client_config(b"not a pem").is_err());
    assert!(
        client_config(b"-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----\n").is_err()
    );
}

#[test]
fn an_error_body_that_echoes_the_token_never_reaches_the_error() {
    // A hostile or misconfigured endpoint that reflects the request (and so the secret) into
    // its error page: the classified error carries no body text.
    let p = pki();
    let secret = TOKEN.split('=').nth(1).unwrap().trim();
    for status in [
        "401 Unauthorized",
        "403 Forbidden",
        "500 Internal Server Error",
        "400 Bad Request",
    ] {
        let echo = format!("Authorization: PVEAPIToken={}", TOKEN.trim());
        let server = tls_server(
            p.leaf.clone(),
            vec![reply(status, "", &echo), reply(status, "", &echo)],
        );
        let mut b = backend(server.port, &p.ca_pem, Limits::default());
        let error = b.read(Route::Version).unwrap_err();
        assert!(
            !format!("{error:?}").contains(secret),
            "{status}: {error:?}"
        );
    }
}
