//! Mapping of PVE `data` members to typed rows (SPEC Appendix A, F05–F07).
//!
//! Rules: missing or null is `None`, never 0/false; an explicit 0/false is kept; a field of
//! the wrong shape becomes `None` plus a fixed diagnostic; a row whose locator fields are
//! invalid is omitted and counted; rows of types outside the declared families are counted,
//! not mapped. Diagnostics and omission reasons are fixed strings — provider text never
//! enters them.

use serde_json::{Map, Value as Json};

/// Smallest and largest valid VMID.
pub const VMID_RANGE: std::ops::RangeInclusive<i64> = 100..=999_999_999;

/// Why a `data` member is unusable as a whole (`provider.schema_violation`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeError {
    VersionNotObject,
    VersionMissing,
    NotAnArray,
}

impl std::fmt::Display for ShapeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::VersionNotObject => "`/version` data is not an object",
            Self::VersionMissing => "`/version` data has no `version` string",
            Self::NotAnArray => "`data` is not an array",
        })
    }
}

/// `/version`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub version: String,
    pub release: Option<String>,
    /// Leading integer of `version`, if any.
    pub major: Option<u32>,
}

/// # Errors
/// [`ShapeError`] when `data` is not an object with a `version` string.
pub fn version(data: &Json) -> Result<Version, ShapeError> {
    let object = data.as_object().ok_or(ShapeError::VersionNotObject)?;
    let version = object
        .get("version")
        .and_then(Json::as_str)
        .ok_or(ShapeError::VersionMissing)?;
    let major = version
        .split('.')
        .next()
        .and_then(|major| major.parse().ok());
    Ok(Version {
        version: version
            .chars()
            .filter(|c| c.is_ascii_graphic())
            .take(64)
            .collect(),
        release: object.get("release").and_then(Json::as_str).map(|r| {
            r.chars()
                .filter(|c| c.is_ascii_graphic())
                .take(64)
                .collect()
        }),
        major,
    })
}

/// The `cluster` entry of `/cluster/status`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ClusterEntry {
    pub name: Option<String>,
    pub quorate: Option<bool>,
    pub nodes: Option<i64>,
}

/// `/cluster/status`: `Some(entry)` when a `cluster` entry exists, `None` for a standalone node.
///
/// # Errors
/// [`ShapeError::NotAnArray`].
pub fn cluster_status(data: &Json) -> Result<Option<ClusterEntry>, ShapeError> {
    let items = data.as_array().ok_or(ShapeError::NotAnArray)?;
    let mut diagnostics = Vec::new();
    Ok(items
        .iter()
        .filter_map(Json::as_object)
        .find(|o| o.get("type").and_then(Json::as_str) == Some("cluster"))
        .map(|o| ClusterEntry {
            name: string(o, "name", &mut diagnostics),
            quorate: boolean(o, "quorate", &mut diagnostics),
            nodes: integer(o, "nodes", &mut diagnostics),
        }))
}

/// A node row.
#[derive(Debug, Clone, PartialEq)]
pub struct NodeRow {
    pub node: String,
    pub status: Option<String>,
    pub cpu_usage: Option<f64>,
    pub cpu_count: Option<i64>,
    pub memory_used: Option<u64>,
    pub memory_total: Option<u64>,
    pub uptime_seconds: Option<u64>,
    pub diagnostics: Vec<String>,
}

/// A QEMU or LXC row.
#[derive(Debug, Clone, PartialEq)]
pub struct GuestRow {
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
    pub disk_used: Option<u64>,
    pub uptime_seconds: Option<u64>,
    pub tags: Option<Vec<String>>,
    pub diagnostics: Vec<String>,
}

/// A storage view row.
#[derive(Debug, Clone, PartialEq)]
pub struct StorageRow {
    pub storage: String,
    pub node: String,
    pub status: Option<String>,
    pub plugin_type: Option<String>,
    pub shared: Option<bool>,
    pub content: Option<Vec<String>>,
    pub disk_used: Option<u64>,
    pub disk_total: Option<u64>,
    pub diagnostics: Vec<String>,
}

/// Rows of one family that were left out, with fixed reasons.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Omitted {
    pub count: usize,
    pub reasons: Vec<&'static str>,
}

impl Omitted {
    fn add(&mut self, reason: &'static str) {
        self.count += 1;
        if !self.reasons.contains(&reason) {
            self.reasons.push(reason);
        }
    }
}

/// `/cluster/resources`, split by family.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Inventory {
    pub nodes: Vec<NodeRow>,
    pub qemu: Vec<GuestRow>,
    pub lxc: Vec<GuestRow>,
    pub storage: Vec<StorageRow>,
    pub omitted_nodes: Omitted,
    pub omitted_qemu: Omitted,
    pub omitted_lxc: Omitted,
    pub omitted_storage: Omitted,
    /// Rows of a type outside the declared families (PVE 8: pool, sdn, openvz; PVE 9 adds network).
    pub unknown_types: usize,
}

/// # Errors
/// [`ShapeError::NotAnArray`].
pub fn resources(data: &Json) -> Result<Inventory, ShapeError> {
    let items = data.as_array().ok_or(ShapeError::NotAnArray)?;
    let mut inventory = Inventory::default();
    for item in items {
        inventory.push(item);
    }
    Ok(inventory.finish())
}

impl Inventory {
    /// Adds one `/cluster/resources` element (used while streaming, SPEC F10).
    pub fn push(&mut self, item: &Json) {
        let Some(object) = item.as_object() else {
            self.unknown_types += 1;
            return;
        };
        match object.get("type").and_then(Json::as_str) {
            Some("node") => match node_row(object) {
                Some(row) => self.nodes.push(row),
                None => self.omitted_nodes.add("node row without a valid `node`"),
            },
            Some(kind @ ("qemu" | "lxc")) => {
                let (rows, omitted) = if kind == "qemu" {
                    (&mut self.qemu, &mut self.omitted_qemu)
                } else {
                    (&mut self.lxc, &mut self.omitted_lxc)
                };
                match guest_row(object, kind == "lxc") {
                    Ok(row) => rows.push(row),
                    Err(reason) => omitted.add(reason),
                }
            }
            Some("storage") => match storage_row(object) {
                Some(row) => self.storage.push(row),
                None => self
                    .omitted_storage
                    .add("storage row without a valid `node` and `storage`"),
            },
            _ => self.unknown_types += 1,
        }
    }

    /// Applies the duplicate rule after the last element.
    #[must_use]
    pub fn finish(mut self) -> Self {
        drop_duplicates(&mut self.nodes, &mut self.omitted_nodes, |r| r.node.clone());
        drop_duplicates(&mut self.qemu, &mut self.omitted_qemu, |r| {
            r.vmid.to_string()
        });
        drop_duplicates(&mut self.lxc, &mut self.omitted_lxc, |r| r.vmid.to_string());
        drop_duplicates(&mut self.storage, &mut self.omitted_storage, |r| {
            format!("{}/{}", r.node, r.storage)
        });
        self
    }
}

/// `/nodes` (fallback when `/cluster/resources` lists no node).
///
/// # Errors
/// [`ShapeError::NotAnArray`].
pub fn nodes(data: &Json) -> Result<(Vec<NodeRow>, Omitted), ShapeError> {
    let items = data.as_array().ok_or(ShapeError::NotAnArray)?;
    let mut rows = Vec::new();
    let mut omitted = Omitted::default();
    for item in items {
        match item.as_object().and_then(node_row) {
            Some(row) => rows.push(row),
            None => omitted.add("node entry without a valid `node`"),
        }
    }
    drop_duplicates(&mut rows, &mut omitted, |r| r.node.clone());
    Ok((rows, omitted))
}

/// Conflicting duplicate locators in one answer: every row with that locator is omitted.
fn drop_duplicates<T>(rows: &mut Vec<T>, omitted: &mut Omitted, key: impl Fn(&T) -> String) {
    let mut counts: std::collections::HashMap<String, usize> =
        std::collections::HashMap::with_capacity(rows.len());
    for row in rows.iter() {
        *counts.entry(key(row)).or_default() += 1;
    }
    if counts.len() == rows.len() {
        return;
    }
    rows.retain(|row| {
        let keep = counts.get(&key(row)).copied().unwrap_or(0) <= 1;
        if !keep {
            omitted.add("duplicate locator in one answer");
        }
        keep
    });
}

fn node_row(o: &Map<String, Json>) -> Option<NodeRow> {
    let node = locator_string(o, "node")?;
    let mut d = Vec::new();
    Some(NodeRow {
        status: string(o, "status", &mut d),
        cpu_usage: percent(o, "cpu", &mut d),
        cpu_count: integer(o, "maxcpu", &mut d),
        memory_used: unsigned(o, "mem", &mut d),
        memory_total: unsigned(o, "maxmem", &mut d),
        uptime_seconds: unsigned(o, "uptime", &mut d),
        node,
        diagnostics: d,
    })
}

fn guest_row(o: &Map<String, Json>, lxc: bool) -> Result<GuestRow, &'static str> {
    let vmid = o
        .get("vmid")
        .and_then(Json::as_i64)
        .filter(|vmid| VMID_RANGE.contains(vmid))
        .ok_or("guest row without an integer `vmid` from 100 to 999999999")?;
    let node = locator_string(o, "node").ok_or("guest row without a valid `node`")?;
    let mut d = Vec::new();
    Ok(GuestRow {
        name: string(o, "name", &mut d),
        status: string(o, "status", &mut d),
        template: boolean(o, "template", &mut d),
        cpu_usage: percent(o, "cpu", &mut d),
        cpu_limit: integer(o, "maxcpu", &mut d),
        memory_used: unsigned(o, "mem", &mut d),
        memory_limit: unsigned(o, "maxmem", &mut d),
        disk_limit: unsigned(o, "maxdisk", &mut d),
        disk_used: if lxc {
            unsigned(o, "disk", &mut d)
        } else {
            None
        },
        uptime_seconds: unsigned(o, "uptime", &mut d),
        tags: list(o, "tags", ';', &mut d),
        vmid,
        node,
        diagnostics: d,
    })
}

fn storage_row(o: &Map<String, Json>) -> Option<StorageRow> {
    let storage = locator_string(o, "storage")?;
    let node = locator_string(o, "node")?;
    let mut d = Vec::new();
    Some(StorageRow {
        status: string(o, "status", &mut d),
        plugin_type: string(o, "plugintype", &mut d),
        shared: boolean(o, "shared", &mut d),
        content: list(o, "content", ',', &mut d),
        disk_used: unsigned(o, "disk", &mut d),
        disk_total: unsigned(o, "maxdisk", &mut d),
        storage,
        node,
        diagnostics: d,
    })
}

/// A locator component: non-empty, at most 128 bytes, no `/` or control characters.
fn locator_string(o: &Map<String, Json>, key: &str) -> Option<String> {
    let value = o.get(key)?.as_str()?;
    (!value.is_empty()
        && value.len() <= 128
        && !value.contains('/')
        && !value.chars().any(char::is_control))
    .then(|| value.to_owned())
}

fn diagnose(d: &mut Vec<String>, key: &str, what: &str) {
    if d.len() < 8 {
        d.push(format!("field `{key}`: {what}; reported as null"));
    }
}

fn string(o: &Map<String, Json>, key: &str, d: &mut Vec<String>) -> Option<String> {
    match o.get(key) {
        None | Some(Json::Null) => None,
        Some(Json::String(s)) => Some(s.clone()),
        Some(_) => {
            diagnose(d, key, "not a string");
            None
        }
    }
}

fn unsigned(o: &Map<String, Json>, key: &str, d: &mut Vec<String>) -> Option<u64> {
    match o.get(key) {
        None | Some(Json::Null) => None,
        Some(Json::Number(n)) => n
            .as_u64()
            .or_else(|| {
                n.as_f64()
                    .filter(|f| f.fract() == 0.0 && *f >= 0.0 && *f < 1.8e19)
                    .map(|f| f as u64)
            })
            .or_else(|| {
                diagnose(d, key, "not a non-negative integer");
                None
            }),
        Some(_) => {
            diagnose(d, key, "not a number");
            None
        }
    }
}

fn integer(o: &Map<String, Json>, key: &str, d: &mut Vec<String>) -> Option<i64> {
    match o.get(key) {
        None | Some(Json::Null) => None,
        Some(Json::Number(n)) => n.as_i64().or_else(|| {
            diagnose(d, key, "not an integer");
            None
        }),
        Some(_) => {
            diagnose(d, key, "not a number");
            None
        }
    }
}

fn boolean(o: &Map<String, Json>, key: &str, d: &mut Vec<String>) -> Option<bool> {
    match o.get(key) {
        None | Some(Json::Null) => None,
        Some(Json::Bool(b)) => Some(*b),
        Some(Json::Number(n)) if n.as_i64() == Some(0) => Some(false),
        Some(Json::Number(n)) if n.as_i64() == Some(1) => Some(true),
        Some(_) => {
            diagnose(d, key, "not 0, 1 or a boolean");
            None
        }
    }
}

/// PVE reports CPU usage as a fraction; the record carries percent 0–100 (derived).
fn percent(o: &Map<String, Json>, key: &str, d: &mut Vec<String>) -> Option<f64> {
    match o.get(key) {
        None | Some(Json::Null) => None,
        Some(Json::Number(n)) => n
            .as_f64()
            .map(|fraction| fraction * 100.0)
            .filter(|p| (0.0..=100.0).contains(p))
            .or_else(|| {
                diagnose(d, key, "outside 0..1");
                None
            }),
        Some(_) => {
            diagnose(d, key, "not a number");
            None
        }
    }
}

fn list(
    o: &Map<String, Json>,
    key: &str,
    separator: char,
    d: &mut Vec<String>,
) -> Option<Vec<String>> {
    string(o, key, d).map(|s| {
        s.split(separator)
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .map(str::to_owned)
            .collect()
    })
}
