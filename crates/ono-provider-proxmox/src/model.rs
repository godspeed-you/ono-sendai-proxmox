//! The v0.1.0 record model (SPEC Appendix A). Plain data, independent of the Ono value types;
//! the component converts these into typed Ono records. No identity is declared to the host
//! (ADR-0020); `locator` is an ordinary, reusable field.

use crate::config::Backend;

/// `coverage` (SPEC F07). `complete` does not exist on purpose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coverage {
    VisibleToCredential,
    Partial,
}

impl Coverage {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::VisibleToCredential => "visible-to-credential",
            Self::Partial => "partial",
        }
    }
}

/// `native_kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeKind {
    Cluster,
    Node,
    Qemu,
    Lxc,
    Storage,
}

impl NativeKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cluster => "cluster",
            Self::Node => "node",
            Self::Qemu => "qemu",
            Self::Lxc => "lxc",
            Self::Storage => "storage",
        }
    }
}

/// Fields every record carries.
#[derive(Debug, Clone, PartialEq)]
pub struct Common {
    pub instance: String,
    pub native_kind: NativeKind,
    pub locator: String,
    pub backend: Backend,
    pub source_route: &'static str,
    /// RFC 3339 local acquisition time.
    pub observed_at: String,
    pub coverage: Coverage,
    /// Always `locator-only` in v0.1.0.
    pub identity_assurance: &'static str,
    /// Sanitized, bounded; never provider text.
    pub diagnostics: Vec<String>,
}

/// `mode` of `pve-cluster`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClusterMode {
    Standalone,
    Cluster,
    Unknown,
}

impl ClusterMode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Standalone => "standalone",
            Self::Cluster => "cluster",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClusterRecord {
    pub common: Common,
    pub mode: ClusterMode,
    pub cluster_name: Option<String>,
    pub quorate: Option<bool>,
    pub nodes_in_cluster: Option<i64>,
    /// `granted` or `denied`.
    pub cluster_status_access: &'static str,
    pub pve_version: String,
    pub pve_release: Option<String>,
    pub nodes_visible: i64,
    pub vms_visible: i64,
    pub containers_visible: i64,
    pub storages_visible: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NodeRecord {
    pub common: Common,
    pub node: String,
    pub status: Option<String>,
    /// Percent 0–100 (derived from the PVE fraction).
    pub cpu_usage: Option<f64>,
    pub cpu_count: Option<i64>,
    pub memory_used: Option<u64>,
    pub memory_total: Option<u64>,
    pub uptime_seconds: Option<u64>,
}

/// `pve-vm` and `pve-container`.
#[derive(Debug, Clone, PartialEq)]
pub struct GuestRecord {
    pub common: Common,
    pub vmid: i64,
    pub node: String,
    pub name: Option<String>,
    pub status: Option<String>,
    pub template: Option<bool>,
    pub cpu_usage: Option<f64>,
    pub cpu_limit: Option<i64>,
    pub memory_used: Option<u64>,
    pub memory_limit: Option<u64>,
    pub disk_limit: Option<u64>,
    /// LXC only; QEMU's `disk` is not a guest filesystem measurement and is not mapped.
    pub disk_used: Option<u64>,
    pub uptime_seconds: Option<u64>,
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StorageRecord {
    pub common: Common,
    pub storage: String,
    pub node: String,
    pub status: Option<String>,
    pub plugin_type: Option<String>,
    pub shared: Option<bool>,
    pub content: Option<Vec<String>>,
    pub disk_used: Option<u64>,
    pub disk_total: Option<u64>,
}

/// One emitted record.
#[derive(Debug, Clone, PartialEq)]
pub enum Record {
    Cluster(ClusterRecord),
    Node(NodeRecord),
    Vm(GuestRecord),
    Container(GuestRecord),
    Storage(StorageRecord),
}

impl Record {
    pub fn common_mut(&mut self) -> &mut Common {
        match self {
            Self::Cluster(r) => &mut r.common,
            Self::Node(r) => &mut r.common,
            Self::Vm(r) | Self::Container(r) => &mut r.common,
            Self::Storage(r) => &mut r.common,
        }
    }

    #[must_use]
    pub const fn common(&self) -> &Common {
        match self {
            Self::Cluster(r) => &r.common,
            Self::Node(r) => &r.common,
            Self::Vm(r) | Self::Container(r) => &r.common,
            Self::Storage(r) => &r.common,
        }
    }
}
