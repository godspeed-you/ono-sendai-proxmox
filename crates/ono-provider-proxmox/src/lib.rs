//! Pure Proxmox VE domain of the Ono-Sendai provider (`io.github.godspeed-you.proxmox`).
//!
//! Nothing here performs I/O or depends on the Ono runtime: configuration parsing and
//! instance selection (ADR-0021), the token grammar (ADR-0007), the route allowlist and
//! request/response bounds (SPEC F03, F10), normalization to the v0.1.0 schemas
//! (SPEC Appendix A), coverage and error classes (F07, F08), and the backend-neutral read
//! service (ADR-0006, F15). Transport backends implement [`service::Backend`].

pub mod config;
pub mod http;
pub mod json;
pub mod model;
pub mod normalize;
pub mod route;
pub mod service;
pub mod token;

/// Fixed layout of the operator's files (ADR-0021). The host resolves `~`.
pub mod paths {
    /// The instance list.
    pub const CONFIG: &str = "~/.config/ono-proxmox/instances.toml";

    /// The token file of an instance. The id is validated by [`crate::config`] first.
    #[must_use]
    pub fn token(instance_id: &str) -> String {
        format!("~/.config/ono-proxmox/credentials/{instance_id}.token")
    }

    /// The CA bundle of an instance.
    #[must_use]
    pub fn ca(instance_id: &str) -> String {
        format!("~/.config/ono-proxmox/ca/{instance_id}.pem")
    }
}
