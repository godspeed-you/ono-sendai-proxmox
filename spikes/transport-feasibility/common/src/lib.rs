//! DISPOSABLE FEASIBILITY SPIKE — transport-independent pieces shared by both spike backends.
//!
//! Everything here is pure: no I/O, no Ono runtime. It exists to show that the allowlist,
//! request construction, response bounding and normalization can be one code path for both the
//! `local-pvesh` and the `https-api` backend. It is not the production domain model.

use serde_json::Value as Json;

/// The only API paths either spike backend will ask for. Exact match; nothing is derived from
/// them, and no query string, suffix or alternative spelling is accepted.
pub const ALLOWED_PATHS: &[&str] = &["/cluster/resources", "/cluster/status", "/nodes", "/storage"];

/// Why a request was refused before any I/O happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    PathNotAllowed(String),
    MethodNotAllowed(String),
    TokenMalformed(&'static str),
    HostMalformed,
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PathNotAllowed(p) => write!(f, "API path {p:?} is not on the read-only allowlist"),
            Self::MethodNotAllowed(m) => write!(f, "HTTP method {m:?} refused: only GET is allowed"),
            Self::TokenMalformed(why) => write!(f, "token file refused: {why}"),
            Self::HostMalformed => write!(f, "host name refused"),
        }
    }
}

/// Checks an API path against [`ALLOWED_PATHS`].
pub fn check_path(path: &str) -> Result<&'static str, Refusal> {
    ALLOWED_PATHS
        .iter()
        .copied()
        .find(|allowed| *allowed == path)
        .ok_or_else(|| Refusal::PathNotAllowed(path.chars().take(80).collect()))
}

/// Only GET leaves the plugin. This is a plugin-side rule: the host broker carries bytes and
/// cannot see the method (core ADR-0573).
pub fn check_method(method: &str) -> Result<(), Refusal> {
    if method == "GET" { Ok(()) } else { Err(Refusal::MethodNotAllowed(method.chars().take(16).collect())) }
}

/// The argument vector for `pvesh`. Fixed shape, no shell, no user-supplied fragments beyond the
/// allowlisted path.
#[must_use]
pub fn pvesh_argv(path: &'static str) -> Vec<String> {
    vec!["get".into(), path.into(), "--output-format".into(), "json".into()]
}

/// A PVE API token as read from a token file: `USER@REALM!TOKENID=SECRET`.
/// The secret is never printed by `Debug`.
pub struct Token {
    header_value: String,
    pub token_id: String,
}

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Token({}=<redacted>)", self.token_id)
    }
}

impl Token {
    /// Parses the file content. One line, optional trailing newline, strict character set, so
    /// the value cannot inject a header or a second request.
    pub fn parse(bytes: &[u8]) -> Result<Self, Refusal> {
        let text = std::str::from_utf8(bytes).map_err(|_| Refusal::TokenMalformed("not UTF-8"))?;
        let text = text.strip_suffix('\n').unwrap_or(text);
        if text.len() > 512 {
            return Err(Refusal::TokenMalformed("longer than 512 bytes"));
        }
        let allowed = |c: char| c.is_ascii_alphanumeric() || "@!=-_.".contains(c);
        if !text.chars().all(allowed) {
            return Err(Refusal::TokenMalformed("unexpected character (whitespace, control or separator)"));
        }
        let (id, secret) = text.split_once('=').ok_or(Refusal::TokenMalformed("missing '='"))?;
        let (user, token_name) = id.split_once('!').ok_or(Refusal::TokenMalformed("missing '!'"))?;
        if !user.contains('@') || token_name.is_empty() || secret.is_empty() || secret.contains('=') {
            return Err(Refusal::TokenMalformed("expected USER@REALM!TOKENID=SECRET"));
        }
        Ok(Self { header_value: format!("PVEAPIToken={text}"), token_id: id.to_owned() })
    }
}

/// An HTTP/1.1 GET for `/api2/json{path}`. The method is fixed in code.
#[must_use]
pub fn build_get(host: &str, path: &'static str, token: &Token) -> Vec<u8> {
    format!(
        "GET /api2/json{path} HTTP/1.1\r\nHost: {host}\r\nAuthorization: {}\r\nAccept: application/json\r\nUser-Agent: ono-proxmox-spike/0\r\nConnection: close\r\n\r\n",
        token.header_value
    )
    .into_bytes()
}

/// A bounded HTTP/1.1 response.
#[derive(Debug)]
pub struct Response {
    pub status: u16,
    pub body: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum HttpError {
    TooLarge,
    Malformed(&'static str),
    Incomplete,
}

/// Parses a complete response (the connection is `Connection: close`). Header block bounded to
/// 64 KiB, body to `max_body`. Supports `Content-Length` and `chunked`; anything else is read to
/// the end of the connection.
pub fn parse_response(raw: &[u8], max_body: usize) -> Result<Response, HttpError> {
    let end = find(raw, b"\r\n\r\n").ok_or(if raw.len() > 65_536 { HttpError::TooLarge } else { HttpError::Incomplete })?;
    if end > 65_536 {
        return Err(HttpError::TooLarge);
    }
    let head = std::str::from_utf8(&raw[..end]).map_err(|_| HttpError::Malformed("header not UTF-8"))?;
    let mut lines = head.split("\r\n");
    let status_line = lines.next().ok_or(HttpError::Malformed("no status line"))?;
    let mut parts = status_line.splitn(3, ' ');
    if !parts.next().is_some_and(|v| v.starts_with("HTTP/1.")) {
        return Err(HttpError::Malformed("not HTTP/1.x"));
    }
    let status = parts.next().and_then(|s| s.parse().ok()).ok_or(HttpError::Malformed("bad status"))?;
    let mut length = None;
    let mut chunked = false;
    for line in lines {
        let (name, value) = line.split_once(':').ok_or(HttpError::Malformed("bad header"))?;
        let value = value.trim();
        if name.eq_ignore_ascii_case("content-length") {
            length = Some(value.parse::<usize>().map_err(|_| HttpError::Malformed("bad content-length"))?);
        } else if name.eq_ignore_ascii_case("transfer-encoding") && value.eq_ignore_ascii_case("chunked") {
            chunked = true;
        }
    }
    let rest = &raw[end + 4..];
    let body = if chunked {
        dechunk(rest, max_body)?
    } else if let Some(n) = length {
        if n > max_body {
            return Err(HttpError::TooLarge);
        }
        if rest.len() < n {
            return Err(HttpError::Incomplete);
        }
        rest[..n].to_vec()
    } else {
        if rest.len() > max_body {
            return Err(HttpError::TooLarge);
        }
        rest.to_vec()
    };
    Ok(Response { status, body })
}

fn dechunk(mut rest: &[u8], max_body: usize) -> Result<Vec<u8>, HttpError> {
    let mut body = Vec::new();
    loop {
        let line_end = find(rest, b"\r\n").ok_or(HttpError::Incomplete)?;
        let size_text = std::str::from_utf8(&rest[..line_end]).map_err(|_| HttpError::Malformed("chunk size"))?;
        let size = usize::from_str_radix(size_text.split(';').next().unwrap_or("").trim(), 16)
            .map_err(|_| HttpError::Malformed("chunk size"))?;
        rest = &rest[line_end + 2..];
        if size == 0 {
            return Ok(body);
        }
        if body.len() + size > max_body {
            return Err(HttpError::TooLarge);
        }
        if rest.len() < size + 2 {
            return Err(HttpError::Incomplete);
        }
        body.extend_from_slice(&rest[..size]);
        rest = &rest[size + 2..];
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// One normalized observation, identical whichever backend produced it.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// `qemu`, `lxc`, `node`, `storage`, `cluster`, or the native type when it is unknown.
    pub kind: String,
    /// Scoped native locator, e.g. `qemu/100`, `node/pve1`, `storage/pve1/local`.
    pub locator: String,
    pub vmid: Option<i64>,
    pub node: Option<String>,
    pub name: Option<String>,
    pub status: Option<String>,
}

/// The outcome of normalizing one API answer.
#[derive(Debug, Default, PartialEq)]
pub struct Normalized {
    pub rows: Vec<Row>,
    /// Rows of a type outside the declared families, counted rather than failing the answer.
    pub unknown_types: usize,
    /// Rows of a declared family whose identity fields were invalid.
    pub invalid_rows: usize,
}

/// Where the JSON came from decides its framing: `pvesh get --output-format json` prints the
/// `data` member itself, the REST API wraps it in `{"data": …}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Framing {
    Pvesh,
    RestEnvelope,
}

pub fn normalize(path: &str, framing: Framing, bytes: &[u8]) -> Result<Normalized, &'static str> {
    let json: Json = serde_json::from_slice(bytes).map_err(|_| "invalid JSON")?;
    let data = match framing {
        Framing::Pvesh => json,
        Framing::RestEnvelope => json.get("data").cloned().ok_or("missing `data` member")?,
    };
    let items = data.as_array().ok_or("`data` is not an array")?;
    let mut out = Normalized::default();
    for item in items {
        let Some(obj) = item.as_object() else {
            out.invalid_rows += 1;
            continue;
        };
        let s = |k: &str| obj.get(k).and_then(Json::as_str).map(str::to_owned);
        let row = match path {
            "/cluster/resources" => match s("type").as_deref() {
                Some(kind @ ("qemu" | "lxc")) => match checked_vmid(obj.get("vmid")) {
                    Some(vmid) => Row { kind: kind.into(), locator: format!("{kind}/{vmid}"), vmid: Some(vmid), node: s("node"), name: s("name"), status: s("status") },
                    None => {
                        out.invalid_rows += 1;
                        continue;
                    }
                },
                Some("node") => match s("node") {
                    Some(node) => Row { kind: "node".into(), locator: format!("node/{node}"), vmid: None, node: Some(node), name: None, status: s("status") },
                    None => {
                        out.invalid_rows += 1;
                        continue;
                    }
                },
                Some("storage") => match (s("node"), s("storage")) {
                    (Some(node), Some(storage)) => Row { kind: "storage".into(), locator: format!("storage/{node}/{storage}"), vmid: None, node: Some(node), name: Some(storage), status: s("status") },
                    _ => {
                        out.invalid_rows += 1;
                        continue;
                    }
                },
                _ => {
                    out.unknown_types += 1;
                    continue;
                }
            },
            "/nodes" => match s("node") {
                Some(node) => Row { kind: "node".into(), locator: format!("node/{node}"), vmid: None, node: Some(node), name: None, status: s("status") },
                None => {
                    out.invalid_rows += 1;
                    continue;
                }
            },
            "/cluster/status" => match (s("type"), s("name")) {
                (Some(kind), Some(name)) => Row { kind: format!("cluster-status:{kind}"), locator: format!("{kind}/{name}"), vmid: None, node: None, name: Some(name), status: None },
                _ => {
                    out.invalid_rows += 1;
                    continue;
                }
            },
            "/storage" => match s("storage") {
                // Only the identifier and type leave the spike: storage configuration can carry
                // server addresses, paths and user names.
                Some(storage) => Row { kind: "storage-config".into(), locator: format!("storage-config/{storage}"), vmid: None, node: None, name: s("type"), status: None },
                None => {
                    out.invalid_rows += 1;
                    continue;
                }
            },
            _ => return Err("path has no normalizer"),
        };
        out.rows.push(row);
    }
    Ok(out)
}

/// A VMID is a JSON integer in PVE's documented range (100..=999999999). Strings, floats and
/// out-of-range numbers are invalid rather than coerced.
fn checked_vmid(value: Option<&Json>) -> Option<i64> {
    let n = value?.as_i64()?;
    (100..=999_999_999).contains(&n).then_some(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist_is_exact() {
        assert!(check_path("/cluster/resources").is_ok());
        for bad in ["/cluster/resources/", "/cluster/resources?type=vm", "/nodes/pve1/qemu", "/../access/users", "/access/users", "cluster/resources", "/CLUSTER/resources", ""] {
            assert!(check_path(bad).is_err(), "{bad} must be refused");
        }
    }

    #[test]
    fn only_get_is_allowed() {
        assert!(check_method("GET").is_ok());
        for bad in ["POST", "PUT", "DELETE", "get", "GET ", "HEAD"] {
            assert!(check_method(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn pvesh_argv_has_no_shell() {
        assert_eq!(pvesh_argv("/nodes"), ["get", "/nodes", "--output-format", "json"]);
    }

    #[test]
    fn token_is_strict_and_redacted() {
        let token = Token::parse(b"ono@pve!readonly=00000000-0000-0000-0000-000000000000\n").unwrap();
        assert_eq!(format!("{token:?}"), "Token(ono@pve!readonly=<redacted>)");
        for bad in [&b"ono@pve!ro=abc\r\nX-Evil: 1"[..], b"ono@pve!ro", b"onopve!ro=abc", b"ono@pve!ro=a b", b"ono@pve!ro=abc=def", b"\xff"] {
            assert!(Token::parse(bad).is_err());
        }
    }

    #[test]
    fn request_is_a_get_to_the_api_prefix() {
        let token = Token::parse(b"ono@pve!ro=secret-value").unwrap();
        let req = String::from_utf8(build_get("pve.test:8006", "/nodes", &token)).unwrap();
        assert!(req.starts_with("GET /api2/json/nodes HTTP/1.1\r\n"));
        assert!(req.contains("Authorization: PVEAPIToken=ono@pve!ro=secret-value\r\n"));
    }

    #[test]
    fn response_bounds() {
        let ok = b"HTTP/1.1 200 OK\r\nContent-Length: 11\r\n\r\n{\"data\":[]}";
        assert_eq!(parse_response(ok, 1024).unwrap().body, b"{\"data\":[]}");
        assert_eq!(parse_response(ok, 4).unwrap_err(), HttpError::TooLarge);
        let chunked = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\n{\"dat\r\n6\r\na\":[]}\r\n0\r\n\r\n";
        assert_eq!(parse_response(chunked, 1024).unwrap().body, b"{\"data\":[]}");
        assert_eq!(parse_response(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nab", 1024).unwrap_err(), HttpError::Incomplete);
        assert!(parse_response(b"SSH-2.0-x\r\n\r\n", 1024).is_err());
    }

    #[test]
    fn both_framings_normalize_identically() {
        let data = include_bytes!("../../fixtures/cluster-resources.json");
        let pvesh = normalize("/cluster/resources", Framing::Pvesh, data).unwrap();
        let wrapped = format!("{{\"data\":{}}}", std::str::from_utf8(data).unwrap());
        let rest = normalize("/cluster/resources", Framing::RestEnvelope, wrapped.as_bytes()).unwrap();
        assert_eq!(pvesh, rest);
        assert_eq!(pvesh.unknown_types, 2, "sdn and the PVE 9 `network` row are counted, not mapped");
        assert_eq!(pvesh.invalid_rows, 2, "string VMID and out-of-range VMID are invalid, not coerced");
        assert!(pvesh.rows.iter().any(|r| r.locator == "qemu/100"));
        assert!(pvesh.rows.iter().any(|r| r.locator == "lxc/101"));
    }

    #[test]
    fn malformed_answers_are_errors_not_empty_results() {
        assert!(normalize("/nodes", Framing::RestEnvelope, b"{}").is_err());
        assert!(normalize("/nodes", Framing::RestEnvelope, b"{\"data\":{}}").is_err());
        assert!(normalize("/nodes", Framing::Pvesh, b"not json").is_err());
    }
}
