//! The complete v0.1.0 route allowlist (SPEC F03). No other request can be expressed.

/// An allowlisted read. Paths are fixed; nothing is derived from input or provider data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Route {
    Version,
    ClusterStatus,
    ClusterResources,
    Nodes,
}

impl Route {
    /// Every route, for tests and documentation.
    pub const ALL: [Route; 4] = [
        Route::Version,
        Route::ClusterStatus,
        Route::ClusterResources,
        Route::Nodes,
    ];

    /// Path relative to `/api2/json`.
    #[must_use]
    pub const fn path(self) -> &'static str {
        match self {
            Self::Version => "/version",
            Self::ClusterStatus => "/cluster/status",
            Self::ClusterResources => "/cluster/resources",
            Self::Nodes => "/nodes",
        }
    }

    /// The template recorded in `source_route`.
    #[must_use]
    pub const fn template(self) -> &'static str {
        match self {
            Self::Version => "GET /version",
            Self::ClusterStatus => "GET /cluster/status",
            Self::ClusterResources => "GET /cluster/resources",
            Self::Nodes => "GET /nodes",
        }
    }
}
