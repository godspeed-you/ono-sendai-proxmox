//! Host calls: brokered file reads and the brokered connection as an `https` transport.
//! The broker decides which files and destinations are reachable; nothing here widens that.

use std::collections::HashSet;
use std::time::Duration;

use ono_kuang_protocol::WireError;
use ono_kuang_sdk::Ctx;
use ono_proxmox_https::{ConnectError, IoError, Recv, Transport};
use serde_json::{Value as Json, json};

/// Largest file the plugin reads (configuration, token, CA bundle).
pub const MAX_FILE_BYTES: usize = 256 * 1024;

/// `filesystem.read` of a whole small file; the host enforces the path scope (ADR-0021).
///
/// # Errors
/// The host's error, unchanged (missing file, scope violation, no grant).
pub fn read_file(ctx: &mut Ctx<'_>, path: &str) -> Result<Vec<u8>, WireError> {
    let answer = ctx.host_call(
        "filesystem.read",
        json!({"path": path, "offset": null, "length": MAX_FILE_BYTES}),
    )?;
    answer
        .get("content")
        .and_then(|content| content.get("$bytes"))
        .and_then(Json::as_str)
        .and_then(unhex)
        .ok_or_else(|| crate::errors::protocol("filesystem.read answered an unexpected shape"))
}

/// The brokered connection as seen by the https backend.
pub struct HostTransport<'a, 'io> {
    ctx: &'a mut Ctx<'io>,
    /// Handles whose stream the host completed: never closed again (core C-13).
    completed: HashSet<u64>,
    /// Data arrived together with completion; `Eof` is reported on the next `recv`.
    eof_pending: HashSet<u64>,
}

impl<'a, 'io> HostTransport<'a, 'io> {
    pub fn new(ctx: &'a mut Ctx<'io>) -> Self {
        Self {
            ctx,
            completed: HashSet::new(),
            eof_pending: HashSet::new(),
        }
    }
}

fn closed(error: &WireError) -> bool {
    error.name == "provider.unavailable"
}

impl Transport for HostTransport<'_, '_> {
    type Error = WireError;
    type Conn = u64;

    fn connect(&mut self, host: &str, port: u16) -> Result<u64, ConnectError<WireError>> {
        match self.ctx.host_call(
            "network.connect",
            json!({"host": host, "port": port, "protocol": "tcp"}),
        ) {
            Ok(answer) => answer.get("handle").and_then(Json::as_u64).ok_or_else(|| {
                ConnectError::Host(crate::errors::protocol(
                    "network.connect answered no handle",
                ))
            }),
            // `provider.unavailable` is the host's "could not be reached"; everything else (no
            // grant, scope violation, consent refused) is the host's decision and passes through.
            Err(error) if closed(&error) => Err(ConnectError::Unreachable),
            Err(error) => Err(ConnectError::Host(error)),
        }
    }

    fn send(&mut self, conn: u64, bytes: &[u8]) -> Result<(), IoError<WireError>> {
        if self.completed.contains(&conn) {
            return Err(IoError::Closed);
        }
        match self.ctx.host_call(
            "streams.emit",
            json!({"handle": conn, "values": [{"$bytes": hex(bytes)}]}),
        ) {
            Ok(_) => Ok(()),
            Err(error) if closed(&error) => Err(IoError::Closed),
            Err(error) => Err(IoError::Host(error)),
        }
    }

    fn recv(&mut self, conn: u64, wait: Duration) -> Result<Recv, IoError<WireError>> {
        if self.eof_pending.remove(&conn) || self.completed.contains(&conn) {
            return Ok(Recv::Eof);
        }
        let deadline = wait.as_secs_f64().max(0.01);
        let next = match self.ctx.host_call(
            "streams.next",
            json!({"handle": conn, "max": 16, "deadline": deadline}),
        ) {
            Ok(next) => next,
            Err(error) if closed(&error) => return Err(IoError::Closed),
            Err(error) => return Err(IoError::Host(error)),
        };
        let mut data = Vec::new();
        for value in next
            .get("values")
            .and_then(Json::as_array)
            .into_iter()
            .flatten()
        {
            if let Some(bytes) = value
                .get("bytes")
                .and_then(|b| b.get("$bytes"))
                .and_then(Json::as_str)
                .and_then(unhex)
            {
                data.extend_from_slice(&bytes);
            }
        }
        if next.get("complete").and_then(Json::as_bool) == Some(true) {
            self.completed.insert(conn);
            if data.is_empty() {
                return Ok(Recv::Eof);
            }
            self.eof_pending.insert(conn);
        }
        Ok(if data.is_empty() {
            Recv::Pending
        } else {
            Recv::Data(data)
        })
    }

    fn close(&mut self, conn: u64) {
        if self.completed.insert(conn) {
            let _ = self
                .ctx
                .host_call("network.close", json!({"connection": conn}));
        }
    }

    fn cancelled(&mut self) -> bool {
        self.ctx.cancelled()
    }
}

#[must_use]
pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(char::from(DIGITS[usize::from(byte >> 4)]));
        out.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
    }
    out
}

#[must_use]
pub fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| {
            text.get(i..i + 2)
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
        })
        .collect()
}
