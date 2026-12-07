//! Instance configuration (ADR-0021, SPEC F02): `~/.config/ono-proxmox/instances.toml`.
//!
//! Errors name the instance and key at fault and never echo a configured value, because an
//! operator might paste a secret into the wrong place.

use toml::Value as Toml;

/// The only accepted `format` value.
pub const FORMAT: &str = "ono-proxmox-instances/1";

/// Default PVE API port.
pub const DEFAULT_PORT: u16 = 8006;

const INSTANCE_KEYS: [&str; 4] = ["id", "alias", "backend", "endpoint"];

/// The transport backend of an instance (ADR-0006). v0.1.0 supports `https-api` only (D-11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    HttpsApi,
}

impl Backend {
    /// The configuration and record spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::HttpsApi => "https-api",
        }
    }
}

/// A validated HTTPS endpoint: host and port, nothing else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    pub host: String,
    pub port: u16,
}

impl Endpoint {
    /// `host:port`, the HTTP `Host` header value.
    #[must_use]
    pub fn authority(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

/// One enrolled PVE administrative domain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instance {
    pub id: String,
    pub alias: String,
    pub backend: Backend,
    pub endpoint: Endpoint,
}

/// The parsed file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub instances: Vec<Instance>,
}

/// Why the configuration was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// TOML syntax error at a line (1-based); the parser's message is not repeated because it
    /// may quote the input.
    Syntax {
        line: Option<usize>,
    },
    /// `format` missing or not [`FORMAT`].
    Format,
    /// A top-level key other than `format` and `instance`.
    UnknownTopLevelKey {
        key: String,
    },
    /// No `[[instance]]` table.
    NoInstances,
    /// An instance entry is not a table.
    NotATable {
        index: usize,
    },
    UnknownKey {
        instance: String,
        key: String,
    },
    MissingKey {
        instance: String,
        key: &'static str,
    },
    WrongType {
        instance: String,
        key: &'static str,
    },
    InvalidId {
        index: usize,
    },
    InvalidAlias {
        instance: String,
    },
    DuplicateId {
        instance: String,
    },
    DuplicateAlias {
        instance: String,
    },
    /// `local-pvesh` or `remote-pvesh`: part of the architecture, deferred (SPEC Appendix D).
    DeferredBackend {
        instance: String,
        backend: &'static str,
    },
    UnknownBackend {
        instance: String,
    },
    InvalidEndpoint {
        instance: String,
        reason: &'static str,
    },
}

impl ConfigError {
    /// Whether the error is an unsupported (deferred) backend, which maps to
    /// `provider.unsupported` rather than a type error (SPEC F02, F08).
    #[must_use]
    pub const fn is_unsupported_backend(&self) -> bool {
        matches!(self, Self::DeferredBackend { .. })
    }
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let file = "~/.config/ono-proxmox/instances.toml";
        match self {
            Self::Syntax { line: Some(line) } => {
                write!(f, "{file}: TOML syntax error on line {line}")
            }
            Self::Syntax { line: None } => write!(f, "{file}: TOML syntax error"),
            Self::Format => write!(f, "{file}: `format` must be \"{FORMAT}\""),
            Self::UnknownTopLevelKey { key } => write!(f, "{file}: unknown top-level key `{key}`"),
            Self::NoInstances => write!(f, "{file}: no `[[instance]]` is configured"),
            Self::NotATable { index } => write!(f, "{file}: instance #{index} is not a table"),
            Self::UnknownKey { instance, key } => {
                write!(f, "{file}: instance `{instance}`: unknown key `{key}`")
            }
            Self::MissingKey { instance, key } => {
                write!(f, "{file}: instance `{instance}`: missing key `{key}`")
            }
            Self::WrongType { instance, key } => {
                write!(f, "{file}: instance `{instance}`: `{key}` must be a string")
            }
            Self::InvalidId { index } => write!(
                f,
                "{file}: instance #{index}: `id` must match ^[a-z][a-z0-9-]{{0,31}}$"
            ),
            Self::InvalidAlias { instance } => write!(
                f,
                "{file}: instance `{instance}`: `alias` must be 1-64 printable characters"
            ),
            Self::DuplicateId { instance } => {
                write!(f, "{file}: instance id `{instance}` is used twice")
            }
            Self::DuplicateAlias { instance } => write!(
                f,
                "{file}: instance `{instance}`: its alias is used by another instance"
            ),
            Self::DeferredBackend { instance, backend } => write!(
                f,
                "{file}: instance `{instance}`: backend `{backend}` is not supported by this release (deferred; only `https-api`)"
            ),
            Self::UnknownBackend { instance } => {
                write!(
                    f,
                    "{file}: instance `{instance}`: unknown `backend` (supported: `https-api`)"
                )
            }
            Self::InvalidEndpoint { instance, reason } => {
                write!(
                    f,
                    "{file}: instance `{instance}`: invalid `endpoint`: {reason}"
                )
            }
        }
    }
}

/// Why no instance could be selected (SPEC F02).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectError {
    /// Several instances and no `--instance`; carries the ids.
    Ambiguous { ids: Vec<String> },
    /// `--instance` names no configured instance; carries the configured ids.
    Unknown { ids: Vec<String> },
}

impl std::fmt::Display for SelectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ambiguous { ids } => write!(
                f,
                "several Proxmox instances are configured; choose one with --instance ({})",
                ids.join(", ")
            ),
            Self::Unknown { ids } => write!(
                f,
                "no configured Proxmox instance has this id (configured: {})",
                ids.join(", ")
            ),
        }
    }
}

impl Config {
    /// Selects the instance for one invocation. `requested` is the `--instance` value, which
    /// is matched exactly and never echoed back.
    ///
    /// # Errors
    /// [`SelectError`] before any I/O.
    pub fn select(&self, requested: Option<&str>) -> Result<&Instance, SelectError> {
        let ids = || {
            self.instances
                .iter()
                .map(|i| i.id.clone())
                .collect::<Vec<_>>()
        };
        match requested {
            Some(id) => self
                .instances
                .iter()
                .find(|i| i.id == id)
                .ok_or_else(|| SelectError::Unknown { ids: ids() }),
            None => match self.instances.as_slice() {
                [only] => Ok(only),
                _ => Err(SelectError::Ambiguous { ids: ids() }),
            },
        }
    }
}

/// Parses and validates the whole file before any network I/O.
///
/// # Errors
/// The first [`ConfigError`] found.
pub fn parse(text: &str) -> Result<Config, ConfigError> {
    let table: toml::Table =
        text.parse()
            .map_err(|error: toml::de::Error| ConfigError::Syntax {
                line: error
                    .span()
                    .map(|span| text[..span.start.min(text.len())].matches('\n').count() + 1),
            })?;
    for key in table.keys() {
        if key != "format" && key != "instance" {
            return Err(ConfigError::UnknownTopLevelKey {
                key: printable_key(key),
            });
        }
    }
    match table.get("format") {
        Some(Toml::String(format)) if format == FORMAT => {}
        _ => return Err(ConfigError::Format),
    }
    let entries = match table.get("instance") {
        Some(Toml::Array(entries)) if !entries.is_empty() => entries,
        _ => return Err(ConfigError::NoInstances),
    };
    let mut instances: Vec<Instance> = Vec::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        let index = index + 1;
        let Toml::Table(entry) = entry else {
            return Err(ConfigError::NotATable { index });
        };
        let id = match entry.get("id") {
            Some(Toml::String(id)) if valid_id(id) => id.clone(),
            Some(_) => return Err(ConfigError::InvalidId { index }),
            None => {
                return Err(ConfigError::MissingKey {
                    instance: format!("#{index}"),
                    key: "id",
                });
            }
        };
        for key in entry.keys() {
            if !INSTANCE_KEYS.contains(&key.as_str()) {
                return Err(ConfigError::UnknownKey {
                    instance: id,
                    key: printable_key(key),
                });
            }
        }
        let string = |key: &'static str| match entry.get(key) {
            Some(Toml::String(value)) => Ok(value.as_str()),
            Some(_) => Err(ConfigError::WrongType {
                instance: id.clone(),
                key,
            }),
            None => Err(ConfigError::MissingKey {
                instance: id.clone(),
                key,
            }),
        };
        let alias = string("alias")?;
        if alias.is_empty() || alias.chars().count() > 64 || alias.chars().any(char::is_control) {
            return Err(ConfigError::InvalidAlias { instance: id });
        }
        let backend = match string("backend")? {
            "https-api" => Backend::HttpsApi,
            "local-pvesh" => {
                return Err(ConfigError::DeferredBackend {
                    instance: id,
                    backend: "local-pvesh",
                });
            }
            "remote-pvesh" => {
                return Err(ConfigError::DeferredBackend {
                    instance: id,
                    backend: "remote-pvesh",
                });
            }
            _ => return Err(ConfigError::UnknownBackend { instance: id }),
        };
        let endpoint =
            parse_endpoint(string("endpoint")?).map_err(|reason| ConfigError::InvalidEndpoint {
                instance: id.clone(),
                reason,
            })?;
        if instances.iter().any(|other| other.id == id) {
            return Err(ConfigError::DuplicateId { instance: id });
        }
        if instances.iter().any(|other| other.alias == alias) {
            return Err(ConfigError::DuplicateAlias { instance: id });
        }
        instances.push(Instance {
            id,
            alias: alias.to_owned(),
            backend,
            endpoint,
        });
    }
    Ok(Config { instances })
}

/// `^[a-z][a-z0-9-]{0,31}$` — also guarantees the derived file paths stay in their directories.
#[must_use]
pub fn valid_id(id: &str) -> bool {
    let mut chars = id.chars();
    matches!(chars.next(), Some('a'..='z'))
        && id.len() <= 32
        && chars.all(|c| matches!(c, 'a'..='z' | '0'..='9' | '-'))
}

/// A key is shown in an error only as printable ASCII, truncated.
fn printable_key(key: &str) -> String {
    key.chars()
        .filter(|c| c.is_ascii_graphic())
        .take(40)
        .collect()
}

/// `https://host[:port]` with nothing else (SPEC F02, ADR-0021).
fn parse_endpoint(text: &str) -> Result<Endpoint, &'static str> {
    let rest = text
        .strip_prefix("https://")
        .ok_or("must start with https://")?;
    if rest.contains(['/', '?', '#']) {
        return Err("must not contain a path, query or fragment");
    }
    if rest.contains('@') {
        return Err("must not contain user information");
    }
    if rest.starts_with('[') {
        return Err("IPv6 literals are not supported in this release");
    }
    let (host, port) = match rest.rsplit_once(':') {
        Some((host, port)) => {
            let port: u16 = port
                .parse()
                .map_err(|_| "port must be a number from 1 to 65535")?;
            if port == 0 {
                return Err("port must be a number from 1 to 65535");
            }
            (host, port)
        }
        None => (rest, DEFAULT_PORT),
    };
    if !valid_host(host) {
        return Err("host must be a DNS name or an IPv4 address");
    }
    Ok(Endpoint {
        host: host.to_ascii_lowercase(),
        port,
    })
}

fn valid_host(host: &str) -> bool {
    if host.is_empty() || host.len() > 253 || host.ends_with('.') {
        return false;
    }
    host.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    })
}
