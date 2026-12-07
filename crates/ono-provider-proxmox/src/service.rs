//! The backend-neutral read service (ADR-0006, SPEC F03, F05–F07, F15).

use crate::config::{Backend as BackendKind, Instance};
use crate::json::{self, EnvelopeError};
use crate::model::{
    ClusterMode, ClusterRecord, Common, Coverage, GuestRecord, NativeKind, NodeRecord, Record,
    StorageRecord,
};
use crate::normalize::{self, GuestRow, NodeRow, Omitted, ShapeError, StorageRow};
use crate::route::Route;

/// Supported PVE major versions (SPEC F03 version gate).
pub const SUPPORTED_MAJORS: [u32; 2] = [8, 9];

/// The five v0.1.0 targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Cluster,
    Node,
    Vm,
    Container,
    Storage,
}

impl Target {
    pub const ALL: [Target; 5] = [
        Target::Cluster,
        Target::Node,
        Target::Vm,
        Target::Container,
        Target::Storage,
    ];

    /// The `get` word.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Cluster => "pve-cluster",
            Self::Node => "pve-node",
            Self::Vm => "pve-vm",
            Self::Container => "pve-container",
            Self::Storage => "pve-storage",
        }
    }
}

/// Exact-match filters, applied after the single inventory read (SPEC F07).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filters {
    pub node: Option<String>,
    pub vmid: Option<i64>,
    pub storage: Option<String>,
}

/// Transport-independent failure classes of one read (SPEC F08).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unavailable {
    Tls,
    Unreachable,
    Server,
    Redirect,
}

impl Unavailable {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Tls => "tls",
            Self::Unreachable => "unreachable",
            Self::Server => "server",
            Self::Redirect => "redirect",
        }
    }
}

/// A failed allowlisted read. `H` carries host errors (grants, scope violations, missing
/// files) unchanged so the component can pass them through (SPEC F08).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError<H> {
    /// HTTP 401.
    Unauthenticated,
    /// HTTP 403.
    Denied,
    /// HTTP 404.
    NotFound,
    /// HTTP 429.
    RateLimited,
    /// Unavailable, with a fixed, sanitized detail (never provider text).
    Unavailable(Unavailable, &'static str),
    /// Unusable HTTP framing or a body over the ceiling.
    Malformed(&'static str),
    Timeout,
    Cancelled,
    Host(H),
}

/// A backend: performs one allowlisted read and returns the response body of a 2xx answer.
pub trait Backend {
    type HostError;
    fn kind(&self) -> BackendKind;
    /// # Errors
    /// [`ReadError`].
    fn read(&mut self, route: Route) -> Result<Vec<u8>, ReadError<Self::HostError>>;
}

/// Why a target could not be answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceError<H> {
    Read {
        route: Route,
        error: ReadError<H>,
    },
    Envelope {
        route: Route,
        error: EnvelopeError,
    },
    Shape {
        route: Route,
        error: ShapeError,
    },
    UnsupportedVersion {
        version: String,
    },
    /// Every row of the requested family was omitted (SPEC F07).
    AllOmitted {
        count: usize,
        reasons: Vec<&'static str>,
    },
}

/// Rows were omitted; the stream ends with `provider.inconclusive` after the records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Omission {
    pub count: usize,
    pub reasons: Vec<&'static str>,
}

/// What one invocation answers.
#[derive(Debug, Clone, PartialEq)]
pub struct Output {
    pub records: Vec<Record>,
    pub omission: Option<Omission>,
}

/// Reads one target for one instance. `observed_at` is the RFC 3339 acquisition time the
/// component obtained from `clock.read` immediately before.
///
/// # Errors
/// [`ServiceError`].
pub fn run<B: Backend>(
    backend: &mut B,
    instance: &Instance,
    target: Target,
    filters: &Filters,
    observed_at: &str,
) -> Result<Output, ServiceError<B::HostError>> {
    let version_data = read_data(backend, Route::Version)?;
    let version = normalize::version(&version_data).map_err(|error| ServiceError::Shape {
        route: Route::Version,
        error,
    })?;
    if !version
        .major
        .is_some_and(|major| SUPPORTED_MAJORS.contains(&major))
    {
        return Err(ServiceError::UnsupportedVersion {
            version: version.version,
        });
    }
    let ctx = Ctx {
        instance: &instance.id,
        backend: backend.kind(),
        observed_at,
    };
    match target {
        Target::Cluster => cluster(backend, &ctx, version),
        Target::Node => {
            let inventory = inventory(backend)?;
            let (rows, omitted, route) =
                if inventory.nodes.is_empty() && inventory.omitted_nodes.count == 0 {
                    let data = read_data(backend, Route::Nodes)?;
                    let (rows, omitted) =
                        normalize::nodes(&data).map_err(|error| ServiceError::Shape {
                            route: Route::Nodes,
                            error,
                        })?;
                    (rows, omitted, Route::Nodes)
                } else {
                    (
                        inventory.nodes,
                        inventory.omitted_nodes,
                        Route::ClusterResources,
                    )
                };
            family(rows, omitted, |row: NodeRow, cov| {
                (filters.node.as_deref().is_none_or(|n| n == row.node))
                    .then(|| Record::Node(node_record(&ctx, route, row, cov)))
            })
        }
        Target::Vm | Target::Container => {
            let inventory = inventory(backend)?;
            let lxc = target == Target::Container;
            let (rows, omitted) = if lxc {
                (inventory.lxc, inventory.omitted_lxc)
            } else {
                (inventory.qemu, inventory.omitted_qemu)
            };
            family(rows, omitted, |row: GuestRow, cov| {
                let keep = filters.node.as_deref().is_none_or(|n| n == row.node)
                    && filters.vmid.is_none_or(|v| v == row.vmid);
                keep.then(|| {
                    let record = guest_record(&ctx, lxc, row, cov);
                    if lxc {
                        Record::Container(record)
                    } else {
                        Record::Vm(record)
                    }
                })
            })
        }
        Target::Storage => {
            let inventory = inventory(backend)?;
            family(
                inventory.storage,
                inventory.omitted_storage,
                |row: StorageRow, cov| {
                    let keep = filters.node.as_deref().is_none_or(|n| n == row.node)
                        && filters.storage.as_deref().is_none_or(|s| s == row.storage);
                    keep.then(|| Record::Storage(storage_record(&ctx, row, cov)))
                },
            )
        }
    }
}

struct Ctx<'a> {
    instance: &'a str,
    backend: BackendKind,
    observed_at: &'a str,
}

impl Ctx<'_> {
    fn common(
        &self,
        kind: NativeKind,
        locator: String,
        route: Route,
        coverage: Coverage,
        diagnostics: Vec<String>,
    ) -> Common {
        Common {
            instance: self.instance.to_owned(),
            native_kind: kind,
            locator,
            backend: self.backend,
            source_route: route.template(),
            observed_at: self.observed_at.to_owned(),
            coverage,
            identity_assurance: "locator-only",
            diagnostics,
        }
    }
}

fn read_data<B: Backend>(
    backend: &mut B,
    route: Route,
) -> Result<serde_json::Value, ServiceError<B::HostError>> {
    let body = backend
        .read(route)
        .map_err(|error| ServiceError::Read { route, error })?;
    json::data(&body).map_err(|error| ServiceError::Envelope { route, error })
}

fn inventory<B: Backend>(
    backend: &mut B,
) -> Result<normalize::Inventory, ServiceError<B::HostError>> {
    // Streamed element by element so a large answer never exists as one JSON tree (SPEC F10).
    let route = Route::ClusterResources;
    let body = backend
        .read(route)
        .map_err(|error| ServiceError::Read { route, error })?;
    let mut inventory = normalize::Inventory::default();
    json::for_each_data_item(&body, &mut |item| inventory.push(&item)).map_err(
        |error| match error {
            json::ItemsError::Envelope(error) => ServiceError::Envelope { route, error },
            json::ItemsError::NotAnArray => ServiceError::Shape {
                route,
                error: ShapeError::NotAnArray,
            },
        },
    )?;
    drop(body);
    Ok(inventory.finish())
}

/// Applies the omission rules of SPEC F07 to one family.
fn family<R, H>(
    rows: Vec<R>,
    omitted: Omitted,
    mut map: impl FnMut(R, Coverage) -> Option<Record>,
) -> Result<Output, ServiceError<H>> {
    if rows.is_empty() && omitted.count > 0 {
        return Err(ServiceError::AllOmitted {
            count: omitted.count,
            reasons: omitted.reasons,
        });
    }
    let coverage = if omitted.count > 0 {
        Coverage::Partial
    } else {
        Coverage::VisibleToCredential
    };
    let records = rows
        .into_iter()
        .filter_map(|row| map(row, coverage))
        .collect();
    let omission = (omitted.count > 0).then_some(Omission {
        count: omitted.count,
        reasons: omitted.reasons,
    });
    Ok(Output { records, omission })
}

fn cluster<B: Backend>(
    backend: &mut B,
    ctx: &Ctx<'_>,
    version: normalize::Version,
) -> Result<Output, ServiceError<B::HostError>> {
    let (mode, entry, access) = match read_data(backend, Route::ClusterStatus) {
        Ok(data) => {
            let entry = normalize::cluster_status(&data).map_err(|error| ServiceError::Shape {
                route: Route::ClusterStatus,
                error,
            })?;
            match entry {
                Some(entry) => (ClusterMode::Cluster, entry, "granted"),
                None => (
                    ClusterMode::Standalone,
                    normalize::ClusterEntry::default(),
                    "granted",
                ),
            }
        }
        Err(ServiceError::Read {
            error: ReadError::Denied,
            ..
        }) => (
            ClusterMode::Unknown,
            normalize::ClusterEntry::default(),
            "denied",
        ),
        Err(other) => return Err(other),
    };
    let inventory = inventory(backend)?;
    let omitted = inventory.omitted_nodes.count
        + inventory.omitted_qemu.count
        + inventory.omitted_lxc.count
        + inventory.omitted_storage.count;
    let mut reasons: Vec<&'static str> = Vec::new();
    for reason in [
        &inventory.omitted_nodes,
        &inventory.omitted_qemu,
        &inventory.omitted_lxc,
        &inventory.omitted_storage,
    ]
    .iter()
    .flat_map(|o| o.reasons.iter())
    {
        if !reasons.contains(reason) {
            reasons.push(reason);
        }
    }
    let coverage = if omitted > 0 {
        Coverage::Partial
    } else {
        Coverage::VisibleToCredential
    };
    let mut diagnostics = Vec::new();
    if access == "denied" {
        diagnostics.push(
            "`/cluster/status` denied (needs Sys.Audit on /); cluster properties unknown"
                .to_owned(),
        );
    }
    let count = |n: usize| i64::try_from(n).unwrap_or(i64::MAX);
    let record = ClusterRecord {
        common: ctx.common(
            NativeKind::Cluster,
            format!("cluster/{}", ctx.instance),
            Route::ClusterStatus,
            coverage,
            diagnostics,
        ),
        mode,
        cluster_name: entry.name,
        quorate: entry.quorate,
        nodes_in_cluster: entry.nodes,
        cluster_status_access: access,
        pve_version: version.version,
        pve_release: version.release,
        nodes_visible: count(inventory.nodes.len()),
        vms_visible: count(inventory.qemu.len()),
        containers_visible: count(inventory.lxc.len()),
        storages_visible: count(inventory.storage.len()),
    };
    Ok(Output {
        records: vec![Record::Cluster(record)],
        omission: (omitted > 0).then_some(Omission {
            count: omitted,
            reasons,
        }),
    })
}

fn node_record(ctx: &Ctx<'_>, route: Route, row: NodeRow, coverage: Coverage) -> NodeRecord {
    NodeRecord {
        common: ctx.common(
            NativeKind::Node,
            format!("node/{}", row.node),
            route,
            coverage,
            row.diagnostics,
        ),
        node: row.node,
        status: row.status,
        cpu_usage: row.cpu_usage,
        cpu_count: row.cpu_count,
        memory_used: row.memory_used,
        memory_total: row.memory_total,
        uptime_seconds: row.uptime_seconds,
    }
}

fn guest_record(ctx: &Ctx<'_>, lxc: bool, row: GuestRow, coverage: Coverage) -> GuestRecord {
    let kind = if lxc {
        NativeKind::Lxc
    } else {
        NativeKind::Qemu
    };
    GuestRecord {
        common: ctx.common(
            kind,
            format!("{}/{}", kind.as_str(), row.vmid),
            Route::ClusterResources,
            coverage,
            row.diagnostics,
        ),
        vmid: row.vmid,
        node: row.node,
        name: row.name,
        status: row.status,
        template: row.template,
        cpu_usage: row.cpu_usage,
        cpu_limit: row.cpu_limit,
        memory_used: row.memory_used,
        memory_limit: row.memory_limit,
        disk_limit: row.disk_limit,
        disk_used: row.disk_used,
        uptime_seconds: row.uptime_seconds,
        tags: row.tags,
    }
}

fn storage_record(ctx: &Ctx<'_>, row: StorageRow, coverage: Coverage) -> StorageRecord {
    StorageRecord {
        common: ctx.common(
            NativeKind::Storage,
            format!("storage/{}/{}", row.node, row.storage),
            Route::ClusterResources,
            coverage,
            row.diagnostics,
        ),
        storage: row.storage,
        node: row.node,
        status: row.status,
        plugin_type: row.plugin_type,
        shared: row.shared,
        content: row.content,
        disk_used: row.disk_used,
        disk_total: row.disk_total,
    }
}
