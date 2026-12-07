//! HTTP/1.1 request construction and bounded response parsing (SPEC F03, F10).
//!
//! The method is fixed to GET in code; the path comes only from [`Route`]; the connection is
//! `Connection: close`, one request per connection.

use crate::route::Route;
use crate::token::Token;

/// Upper bound of the response header block.
pub const MAX_HEADER_BYTES: usize = 64 * 1024;

/// Upper bound of a decoded response body (SPEC F10).
pub const MAX_BODY_BYTES: usize = 16 * 1024 * 1024;

/// The bytes of `GET /api2/json<route>` for `authority` (`host:port`).
#[must_use]
pub fn build_get(authority: &str, route: Route, token: &Token) -> Vec<u8> {
    format!(
        "GET /api2/json{path} HTTP/1.1\r\nHost: {authority}\r\nAuthorization: {auth}\r\nAccept: application/json\r\nUser-Agent: ono-proxmox/{version}\r\nConnection: close\r\n\r\n",
        path = route.path(),
        auth = token.authorization_value(),
        version = env!("CARGO_PKG_VERSION"),
    )
    .into_bytes()
}

/// A complete, bounded response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub body: Vec<u8>,
    /// `Retry-After` in seconds, when present as delta-seconds.
    pub retry_after: Option<u64>,
}

/// Why a response could not be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpError {
    /// More bytes are needed (the caller keeps reading).
    Incomplete,
    /// Header block or body exceeds its ceiling.
    TooLarge,
    /// Not a well-formed HTTP/1.x response.
    Malformed(&'static str),
}

/// Parses `raw` as one response. `eof` says the peer closed the connection, which completes a
/// body that has neither `Content-Length` nor chunked encoding.
///
/// # Errors
/// [`HttpError`]; `Incomplete` while the response is not finished and `eof` is false.
pub fn parse_response(raw: &[u8], eof: bool) -> Result<Response, HttpError> {
    let Some(end) = find(raw, b"\r\n\r\n") else {
        if raw.len() > MAX_HEADER_BYTES {
            return Err(HttpError::TooLarge);
        }
        return Err(if eof {
            HttpError::Malformed("connection closed inside the header")
        } else {
            HttpError::Incomplete
        });
    };
    if end > MAX_HEADER_BYTES {
        return Err(HttpError::TooLarge);
    }
    let head = std::str::from_utf8(&raw[..end])
        .map_err(|_| HttpError::Malformed("header is not UTF-8"))?;
    let mut lines = head.split("\r\n");
    let status_line = lines.next().unwrap_or_default();
    let mut parts = status_line.splitn(3, ' ');
    if !matches!(parts.next(), Some("HTTP/1.1" | "HTTP/1.0")) {
        return Err(HttpError::Malformed("not an HTTP/1.x status line"));
    }
    let status: u16 = parts
        .next()
        .filter(|code| code.len() == 3)
        .and_then(|code| code.parse().ok())
        .ok_or(HttpError::Malformed("bad status code"))?;
    let mut length: Option<usize> = None;
    let mut chunked = false;
    let mut retry_after = None;
    for line in lines {
        let (name, value) = line
            .split_once(':')
            .ok_or(HttpError::Malformed("bad header line"))?;
        let value = value.trim();
        if name.eq_ignore_ascii_case("content-length") {
            let parsed = value
                .parse::<usize>()
                .map_err(|_| HttpError::Malformed("bad content-length"))?;
            if length.is_some_and(|previous| previous != parsed) {
                return Err(HttpError::Malformed("conflicting content-length"));
            }
            length = Some(parsed);
        } else if name.eq_ignore_ascii_case("transfer-encoding") {
            if value.eq_ignore_ascii_case("chunked") {
                chunked = true;
            } else {
                return Err(HttpError::Malformed("unsupported transfer-encoding"));
            }
        } else if name.eq_ignore_ascii_case("retry-after") {
            retry_after = value.parse::<u64>().ok();
        }
    }
    if chunked && length.is_some() {
        return Err(HttpError::Malformed("both content-length and chunked"));
    }
    let rest = &raw[end + 4..];
    let body = if chunked {
        dechunk(rest, eof)?
    } else if let Some(length) = length {
        if length > MAX_BODY_BYTES {
            return Err(HttpError::TooLarge);
        }
        if rest.len() < length {
            return Err(if eof {
                HttpError::Malformed("connection closed before the body ended")
            } else {
                HttpError::Incomplete
            });
        }
        rest[..length].to_vec()
    } else {
        if rest.len() > MAX_BODY_BYTES {
            return Err(HttpError::TooLarge);
        }
        if !eof {
            return Err(HttpError::Incomplete);
        }
        rest.to_vec()
    };
    Ok(Response {
        status,
        body,
        retry_after,
    })
}

fn dechunk(mut rest: &[u8], eof: bool) -> Result<Vec<u8>, HttpError> {
    let incomplete = || {
        if eof {
            HttpError::Malformed("connection closed inside a chunk")
        } else {
            HttpError::Incomplete
        }
    };
    let mut body = Vec::new();
    loop {
        let line_end = find(rest, b"\r\n").ok_or_else(incomplete)?;
        let size_text = std::str::from_utf8(&rest[..line_end])
            .map_err(|_| HttpError::Malformed("chunk size"))?;
        let size_text = size_text.split(';').next().unwrap_or_default().trim();
        if size_text.is_empty() || size_text.len() > 8 {
            return Err(HttpError::Malformed("chunk size"));
        }
        let size =
            usize::from_str_radix(size_text, 16).map_err(|_| HttpError::Malformed("chunk size"))?;
        rest = &rest[line_end + 2..];
        if size == 0 {
            return Ok(body);
        }
        if body.len().saturating_add(size) > MAX_BODY_BYTES {
            return Err(HttpError::TooLarge);
        }
        if rest.len() < size + 2 {
            return Err(incomplete());
        }
        if &rest[size..size + 2] != b"\r\n" {
            return Err(HttpError::Malformed("chunk not terminated"));
        }
        body.extend_from_slice(&rest[..size]);
        rest = &rest[size + 2..];
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}
