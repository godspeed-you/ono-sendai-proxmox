//! Mapping of domain failures to core error values (SPEC F08). Messages carry the instance
//! and the route template, never response bodies, headers, provider text or token material.

use ono_core::ErrorCode;
use ono_kuang_protocol::WireError;
use ono_provider_proxmox::config::{ConfigError, SelectError};
use ono_provider_proxmox::service::{ReadError, ServiceError};

pub fn protocol(message: &str) -> WireError {
    WireError::from_core(ErrorCode::ProviderUnavailable, message.to_owned())
}

pub fn config(error: &ConfigError) -> WireError {
    let code = match error {
        ConfigError::DeferredBackend { .. } | ConfigError::UnknownBackend { .. } => {
            ErrorCode::ProviderUnsupported
        }
        ConfigError::UnknownKey { .. } | ConfigError::UnknownTopLevelKey { .. } => {
            ErrorCode::TypeUnknownField
        }
        _ => ErrorCode::TypeMismatch,
    };
    WireError::from_core(code, error.to_string())
}

pub fn select(error: &SelectError) -> WireError {
    let code = match error {
        SelectError::Ambiguous { .. } => ErrorCode::ResolveAmbiguous,
        SelectError::Unknown { .. } => ErrorCode::ResolveTargetNotFound,
    };
    WireError::from_core(code, error.to_string())
}

pub fn file(what: &str, instance: &str, error: impl std::fmt::Display) -> WireError {
    WireError::from_core(
        ErrorCode::TypeMismatch,
        format!("instance `{instance}`: {what}: {error}"),
    )
}

pub fn service(instance: &str, error: ServiceError<WireError>) -> WireError {
    match error {
        ServiceError::Read { route, error } => {
            let at = format!("instance `{instance}`: {}", route.template());
            match error {
                ReadError::Host(host) => host,
                ReadError::Unauthenticated => WireError::from_core(
                    ErrorCode::ProviderAuthenticationFailed,
                    format!("{at}: authentication failed (HTTP 401); not retried"),
                ),
                ReadError::Denied => WireError::from_core(
                    ErrorCode::ProviderAuthorizationDenied,
                    format!("{at}: authorization denied (HTTP 403); not retried"),
                ),
                ReadError::NotFound => WireError::from_core(
                    ErrorCode::ProviderUnsupported,
                    format!("{at}: route not found (HTTP 404); this is not a deletion"),
                ),
                ReadError::RateLimited => WireError::from_core(
                    ErrorCode::ProviderRateLimited,
                    format!("{at}: rate limited (HTTP 429)"),
                ),
                ReadError::Unavailable(class, detail) => WireError::from_core(
                    ErrorCode::ProviderUnavailable,
                    format!("{at}: unavailable [{}]: {detail}", class.as_str()),
                ),
                ReadError::Malformed(reason) => WireError::from_core(
                    ErrorCode::ProviderSchemaViolation,
                    format!("{at}: unusable answer: {reason}"),
                ),
                ReadError::Timeout => WireError::from_core(
                    ErrorCode::KuangRuntimeTimeout,
                    format!("{at}: deadline exceeded"),
                ),
                ReadError::Cancelled => {
                    WireError::from_core(ErrorCode::KuangRuntimeTimeout, format!("{at}: cancelled"))
                }
            }
        }
        ServiceError::Envelope { route, error } => WireError::from_core(
            ErrorCode::ProviderSchemaViolation,
            format!("instance `{instance}`: {}: {error}", route.template()),
        ),
        ServiceError::Shape { route, error } => WireError::from_core(
            ErrorCode::ProviderSchemaViolation,
            format!("instance `{instance}`: {}: {error}", route.template()),
        ),
        ServiceError::UnsupportedVersion { version } => WireError::from_core(
            ErrorCode::ProviderUnsupported,
            format!(
                "instance `{instance}`: PVE {version} is not supported by this release (supported: 8.x, 9.x)"
            ),
        ),
        ServiceError::AllOmitted { count, reasons } => inconclusive(instance, count, &reasons),
    }
}

pub fn inconclusive(instance: &str, count: usize, reasons: &[&str]) -> WireError {
    WireError::from_core(
        ErrorCode::ProviderInconclusive,
        format!(
            "instance `{instance}`: {count} row(s) omitted ({}); the answer is partial",
            reasons.join("; ")
        ),
    )
}
