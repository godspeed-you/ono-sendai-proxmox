//! Domain records as typed Ono records (SPEC Appendix A).

use std::sync::Arc;

use ono_provider_proxmox::model::{Common, Record};
use ono_value::{ByteSize, Duration, Percent, Provenance, RecordValue, Schema, Value};

use crate::contributions;

fn text(value: &str) -> Value {
    Value::String(value.into())
}

fn opt_text(value: Option<&String>) -> Value {
    value.map_or(Value::Null, |v| text(v))
}

fn opt_int(value: Option<i64>) -> Value {
    value.map_or(Value::Null, |v| Value::Int(i128::from(v)))
}

fn opt_bool(value: Option<bool>) -> Value {
    value.map_or(Value::Null, Value::Bool)
}

fn opt_bytes(value: Option<u64>) -> Value {
    value.map_or(Value::Null, |v| {
        Value::ByteSize(ByteSize::from_bytes(u128::from(v)))
    })
}

fn opt_percent(value: Option<f64>) -> Value {
    value.map_or(Value::Null, |v| Value::Percent(Percent::new(v)))
}

fn opt_seconds(value: Option<u64>) -> Value {
    value.map_or(Value::Null, |s| {
        Value::Duration(Duration::from_nanoseconds(i128::from(s) * 1_000_000_000))
    })
}

fn opt_list(value: Option<&Vec<String>>) -> Value {
    value.map_or(Value::Null, |items| {
        Value::List(items.iter().map(|item| text(item)).collect())
    })
}

/// Builds the record value; `observed_at` must be a valid RFC 3339 timestamp.
///
/// # Errors
/// A message naming the field that did not fit its declared type (a defect, not provider data).
pub fn record(record: &Record, schemas: &Schemas) -> Result<Value, String> {
    let common = record.common();
    let (schema, mut fields): (&Arc<Schema>, Vec<(&str, Value)>) = match record {
        Record::Cluster(r) => (
            &schemas.cluster,
            vec![
                ("mode", text(r.mode.as_str())),
                ("cluster_name", opt_text(r.cluster_name.as_ref())),
                ("quorate", opt_bool(r.quorate)),
                ("nodes_in_cluster", opt_int(r.nodes_in_cluster)),
                ("cluster_status_access", text(r.cluster_status_access)),
                ("pve_version", text(&r.pve_version)),
                ("pve_release", opt_text(r.pve_release.as_ref())),
                ("nodes_visible", Value::Int(i128::from(r.nodes_visible))),
                ("vms_visible", Value::Int(i128::from(r.vms_visible))),
                (
                    "containers_visible",
                    Value::Int(i128::from(r.containers_visible)),
                ),
                (
                    "storages_visible",
                    Value::Int(i128::from(r.storages_visible)),
                ),
            ],
        ),
        Record::Node(r) => (
            &schemas.node,
            vec![
                ("node", text(&r.node)),
                ("status", opt_text(r.status.as_ref())),
                ("cpu_usage", opt_percent(r.cpu_usage)),
                ("cpu_count", opt_int(r.cpu_count)),
                ("memory_used", opt_bytes(r.memory_used)),
                ("memory_total", opt_bytes(r.memory_total)),
                ("uptime", opt_seconds(r.uptime_seconds)),
            ],
        ),
        Record::Vm(r) | Record::Container(r) => {
            let container = matches!(record, Record::Container(_));
            let mut fields = vec![
                ("vmid", Value::Int(i128::from(r.vmid))),
                ("node", text(&r.node)),
                ("name", opt_text(r.name.as_ref())),
                ("status", opt_text(r.status.as_ref())),
                ("template", opt_bool(r.template)),
                ("cpu_usage", opt_percent(r.cpu_usage)),
                ("cpu_limit", opt_int(r.cpu_limit)),
                ("memory_used", opt_bytes(r.memory_used)),
                ("memory_limit", opt_bytes(r.memory_limit)),
                ("disk_limit", opt_bytes(r.disk_limit)),
                ("uptime", opt_seconds(r.uptime_seconds)),
                ("tags", opt_list(r.tags.as_ref())),
            ];
            if container {
                fields.push(("disk_used", opt_bytes(r.disk_used)));
            }
            (
                if container {
                    &schemas.container
                } else {
                    &schemas.vm
                },
                fields,
            )
        }
        Record::Storage(r) => (
            &schemas.storage,
            vec![
                ("storage", text(&r.storage)),
                ("node", text(&r.node)),
                ("status", opt_text(r.status.as_ref())),
                ("plugin_type", opt_text(r.plugin_type.as_ref())),
                ("shared", opt_bool(r.shared)),
                ("content", opt_list(r.content.as_ref())),
                ("disk_used", opt_bytes(r.disk_used)),
                ("disk_total", opt_bytes(r.disk_total)),
            ],
        ),
    };
    fields.extend(common_fields(common)?);
    let mut builder = RecordValue::builder(
        Arc::clone(schema),
        Provenance::local("plugin-self", schema.id().clone()),
    );
    for (name, value) in fields {
        builder = builder
            .set(name, value)
            .map_err(|error| format!("field `{name}`: {}", error.message()))?;
    }
    Ok(Value::Record(Arc::new(builder.build())))
}

fn common_fields(common: &Common) -> Result<Vec<(&'static str, Value)>, String> {
    let observed: jiff::Timestamp = common
        .observed_at
        .parse()
        .map_err(|_| "observed_at is not RFC 3339".to_owned())?;
    Ok(vec![
        ("instance", text(&common.instance)),
        ("native_kind", text(common.native_kind.as_str())),
        ("locator", text(&common.locator)),
        ("backend", text(common.backend.as_str())),
        ("source_route", text(common.source_route)),
        ("observed_at", Value::Timestamp(observed)),
        ("coverage", text(common.coverage.as_str())),
        ("identity_assurance", text(common.identity_assurance)),
        (
            "diagnostics",
            if common.diagnostics.is_empty() {
                Value::Null
            } else {
                Value::List(common.diagnostics.iter().map(|d| text(d)).collect())
            },
        ),
    ])
}

/// The five schemas, built once per invocation from the contribution table.
pub struct Schemas {
    pub cluster: Arc<Schema>,
    pub node: Arc<Schema>,
    pub vm: Arc<Schema>,
    pub container: Arc<Schema>,
    pub storage: Arc<Schema>,
}

impl Schemas {
    /// # Errors
    /// A message if a schema does not validate (a defect caught by unit tests).
    pub fn build() -> Result<Self, String> {
        let one = |index: usize| -> Result<Arc<Schema>, String> {
            contributions::TARGETS[index]
                .schema()
                .to_schema()
                .map(Arc::new)
                .map_err(|error| error.to_string())
        };
        Ok(Self {
            cluster: one(0)?,
            node: one(1)?,
            vm: one(2)?,
            container: one(3)?,
            storage: one(4)?,
        })
    }
}
