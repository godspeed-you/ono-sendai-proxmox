//! Targets and schemas (SPEC F01, F06, Appendix A). One table drives the handshake and the
//! on-disk contribution files, so they cannot drift (checked by `tests::on_disk_*`).
//! Every schema declares an empty identity list (ADR-0020).

use ono_kuang_protocol::{
    Answer, ParameterContribution, SchemaContribution, SchemaFieldContribution, TargetContribution,
};
use ono_provider_proxmox::service::Target;

pub const PACKAGE: &str = "io.github.godspeed-you.proxmox";

/// (name, type, nullable, doc)
pub type Field = (&'static str, &'static str, bool, &'static str);

const COMMON: [Field; 9] = [
    ("instance", "string", false, "Configured instance id."),
    (
        "native_kind",
        "enum<cluster|node|qemu|lxc|storage>",
        false,
        "PVE object kind.",
    ),
    (
        "locator",
        "string",
        false,
        "Scoped native locator, e.g. `qemu/100`. Reusable: equal locators in two reads are not proof of the same object.",
    ),
    (
        "backend",
        "enum<https-api|local-pvesh|remote-pvesh>",
        false,
        "Transport that produced the record; always `https-api` in v0.1.0.",
    ),
    (
        "source_route",
        "string",
        false,
        "API route template the record came from.",
    ),
    (
        "observed_at",
        "timestamp",
        false,
        "Local acquisition time (clock.read), not a remote event time.",
    ),
    (
        "coverage",
        "enum<visible-to-credential|partial>",
        false,
        "`visible-to-credential`: complete for what this token may see; `partial`: rows were omitted. Never complete for the whole system.",
    ),
    (
        "identity_assurance",
        "enum<locator-only|verified-incarnation>",
        false,
        "`locator-only` in v0.1.0: no lifetime identity is claimed.",
    ),
    (
        "diagnostics",
        "list<string>",
        true,
        "Sanitized notes about fields reported as null.",
    ),
];

const CLUSTER: [Field; 11] = [
    (
        "mode",
        "enum<standalone|cluster|unknown>",
        false,
        "From `/cluster/status`; `unknown` when it was denied.",
    ),
    ("cluster_name", "string", true, "`cluster` entry `name`."),
    ("quorate", "bool", true, "`cluster` entry `quorate`."),
    ("nodes_in_cluster", "int", true, "`cluster` entry `nodes`."),
    (
        "cluster_status_access",
        "enum<granted|denied>",
        false,
        "Whether `/cluster/status` was readable (needs Sys.Audit on /).",
    ),
    ("pve_version", "string", false, "`/version` `version`."),
    ("pve_release", "string", true, "`/version` `release`."),
    (
        "nodes_visible",
        "int",
        false,
        "Valid node rows visible to this token.",
    ),
    (
        "vms_visible",
        "int",
        false,
        "Valid QEMU rows visible to this token.",
    ),
    (
        "containers_visible",
        "int",
        false,
        "Valid LXC rows visible to this token.",
    ),
    (
        "storages_visible",
        "int",
        false,
        "Valid storage view rows visible to this token.",
    ),
];

const NODE: [Field; 7] = [
    ("node", "string", false, "Node name."),
    ("status", "string", true, "Native status, e.g. `online`."),
    (
        "cpu_usage",
        "percent",
        true,
        "Derived: PVE `cpu` fraction x 100.",
    ),
    ("cpu_count", "int", true, "`maxcpu`."),
    ("memory_used", "bytesize", true, "`mem`."),
    ("memory_total", "bytesize", true, "`maxmem`."),
    ("uptime", "duration", true, "`uptime` seconds."),
];

const VM: [Field; 12] = [
    (
        "vmid",
        "int",
        false,
        "VMID (reusable locator, not identity).",
    ),
    ("node", "string", false, "Placement node, not identity."),
    ("name", "string", true, "Guest name (untrusted text)."),
    ("status", "string", true, "Native status, e.g. `running`."),
    ("template", "bool", true, "Template flag."),
    (
        "cpu_usage",
        "percent",
        true,
        "Derived: PVE `cpu` fraction x 100.",
    ),
    ("cpu_limit", "int", true, "`maxcpu` (configured vCPUs)."),
    ("memory_used", "bytesize", true, "`mem`."),
    ("memory_limit", "bytesize", true, "`maxmem`."),
    ("disk_limit", "bytesize", true, "`maxdisk`."),
    ("uptime", "duration", true, "`uptime` seconds."),
    (
        "tags",
        "list<string>",
        true,
        "`tags` split on `;` (untrusted text).",
    ),
];

/// `pve-container`: as `pve-vm`, plus `disk_used` (SPEC Appendix A).
const CONTAINER: [Field; 13] = [
    VM[0],
    VM[1],
    VM[2],
    VM[3],
    VM[4],
    VM[5],
    VM[6],
    VM[7],
    VM[8],
    VM[9],
    VM[10],
    VM[11],
    (
        "disk_used",
        "bytesize",
        true,
        "`disk`: LXC root filesystem usage as reported.",
    ),
];

const STORAGE: [Field; 8] = [
    ("storage", "string", false, "Storage id."),
    ("node", "string", false, "Node of this storage view."),
    ("status", "string", true, "Native status."),
    ("plugin_type", "string", true, "`plugintype`."),
    (
        "shared",
        "bool",
        true,
        "`shared`; never used to merge views.",
    ),
    ("content", "list<string>", true, "`content` split on `,`."),
    ("disk_used", "bytesize", true, "`disk`."),
    ("disk_total", "bytesize", true, "`maxdisk`."),
];

/// Static description of one target.
pub struct TargetSpec {
    pub target: Target,
    pub schema_name: &'static str,
    pub display: &'static str,
    pub summary: &'static str,
    pub fields: &'static [Field],
    pub options: &'static [(&'static str, &'static str, &'static str)],
}

const INSTANCE_OPTION: (&str, &str, &str) = (
    "instance",
    "string",
    "Configured instance id. Required when more than one instance is configured.",
);
const NODE_OPTION: (&str, &str, &str) =
    ("node", "string", "Only objects on this node (exact match).");
const VMID_OPTION: (&str, &str, &str) = (
    "vmid",
    "int",
    "Only the guest with this VMID (exact match; VMIDs are reusable).",
);
const STORAGE_OPTION: (&str, &str, &str) =
    ("storage", "string", "Only this storage id (exact match).");

pub const TARGETS: [TargetSpec; 5] = [
    TargetSpec {
        target: Target::Cluster,
        schema_name: "cluster",
        display: "PveCluster",
        summary: "The Proxmox VE administrative domain of one instance: version, cluster mode and what this token can see (read-only).",
        fields: &CLUSTER,
        options: &[INSTANCE_OPTION],
    },
    TargetSpec {
        target: Target::Node,
        schema_name: "node",
        display: "PveNode",
        summary: "Proxmox VE nodes visible to the instance token (read-only).",
        fields: &NODE,
        options: &[INSTANCE_OPTION, NODE_OPTION],
    },
    TargetSpec {
        target: Target::Vm,
        schema_name: "vm",
        display: "PveVm",
        summary: "QEMU guests visible to the instance token; VMIDs are reusable locators (read-only).",
        fields: &VM,
        options: &[INSTANCE_OPTION, NODE_OPTION, VMID_OPTION],
    },
    TargetSpec {
        target: Target::Container,
        schema_name: "container",
        display: "PveContainer",
        summary: "LXC containers visible to the instance token; VMIDs are reusable locators (read-only).",
        fields: &CONTAINER,
        options: &[INSTANCE_OPTION, NODE_OPTION, VMID_OPTION],
    },
    TargetSpec {
        target: Target::Storage,
        schema_name: "storage",
        display: "PveStorage",
        summary: "Node-scoped storage views visible to the instance token (read-only).",
        fields: &STORAGE,
        options: &[INSTANCE_OPTION, NODE_OPTION, STORAGE_OPTION],
    },
];

pub const IDENTITY_DOC: &str = "No identity is declared: records are values, not places (ADR-0020). `instance`, `native_kind` and `locator` locate an object within one read; VMIDs and names are reused by Proxmox, so equal locators in two reads are not proof of the same object.";

impl TargetSpec {
    #[must_use]
    pub fn schema_id(&self) -> String {
        format!("{PACKAGE}.{}/1", self.schema_name)
    }

    /// Common fields followed by the target's own.
    pub fn all_fields(&self) -> impl Iterator<Item = &'static Field> {
        COMMON.iter().chain(self.fields.iter())
    }

    #[must_use]
    pub fn schema(&self) -> SchemaContribution {
        SchemaContribution {
            id: self.schema_id(),
            name: self.display.to_owned(),
            summary: self.summary.to_owned(),
            identity: Vec::new(),
            fields: self
                .all_fields()
                .map(|(name, ty, nullable, _)| SchemaFieldContribution {
                    name: (*name).to_owned(),
                    field_type: (*ty).to_owned(),
                    required: !nullable,
                    nullable: *nullable,
                })
                .collect(),
        }
    }

    #[must_use]
    pub fn contribution(&self) -> TargetContribution {
        TargetContribution {
            name: self.target.name().to_owned(),
            schema: self.schema_id(),
            summary: self.summary.to_owned(),
            identity_doc: IDENTITY_DOC.to_owned(),
            options: self
                .options
                .iter()
                .map(|(name, ty, doc)| ParameterContribution {
                    name: (*name).to_owned(),
                    declared_type: (*ty).to_owned(),
                    doc: (*doc).to_owned(),
                    repeatable: false,
                    optional_value: false,
                    default: None,
                })
                .collect(),
            answer: Answer::Bounded,
            roles: Vec::new(),
            parent: None,
        }
    }
}

#[cfg(test)]
/// YAML string scalar (JSON-style double quotes are valid YAML).
fn quote(text: &str) -> String {
    serde_json::Value::String(text.to_owned()).to_string()
}

/// `package/contributions/targets.yaml`.
#[cfg(test)]
#[must_use]
pub fn render_targets_yaml() -> String {
    let mut out = String::from(
        "# GENERATED from crates/ono-proxmox-plugin/src/contributions.rs — do not edit by hand.\n# Regenerate: UPDATE_CONTRIBUTIONS=1 cargo test -p ono-proxmox-plugin on_disk\ntargets:\n",
    );
    for spec in &TARGETS {
        out += &format!(
            "  - name: {}\n    schema: {}\n    summary: {}\n    identity_doc: {}\n    answer: bounded\n    options:\n",
            spec.target.name(),
            spec.schema_id(),
            quote(spec.summary),
            quote(IDENTITY_DOC)
        );
        for (name, ty, doc) in spec.options {
            out += &format!(
                "      - name: {name}\n        type: {ty}\n        doc: {}\n",
                quote(doc)
            );
        }
    }
    out
}

/// `package/contributions/schemas.yaml`.
#[cfg(test)]
#[must_use]
pub fn render_schemas_yaml() -> String {
    let mut out = String::from(
        "# GENERATED from crates/ono-proxmox-plugin/src/contributions.rs — do not edit by hand.\n# Regenerate: UPDATE_CONTRIBUTIONS=1 cargo test -p ono-proxmox-plugin on_disk\nschemas:\n",
    );
    let mut seen = Vec::new();
    for spec in &TARGETS {
        if seen.contains(&spec.schema_name) {
            continue;
        }
        seen.push(spec.schema_name);
        out += &format!(
            "  - id: {}\n    name: {}\n    summary: {}\n    identity: []\n    fields:\n",
            spec.schema_id(),
            spec.display,
            quote(spec.summary)
        );
        for (name, ty, nullable, doc) in spec.all_fields() {
            let presence = if *nullable {
                "nullable: true"
            } else {
                "required: true"
            };
            out += &format!(
                "      {name}:\n        type: {}\n        {presence}\n        doc: {}\n",
                quote(ty),
                quote(doc)
            );
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(path: &str, rendered: &str) {
        let full = format!(
            "{}/../../package/contributions/{path}",
            env!("CARGO_MANIFEST_DIR")
        );
        if std::env::var_os("UPDATE_CONTRIBUTIONS").is_some() {
            std::fs::write(&full, rendered).expect("write contributions");
        }
        let on_disk = std::fs::read_to_string(&full).unwrap_or_default();
        assert_eq!(
            on_disk, rendered,
            "{path} drifted from contributions.rs; regenerate it"
        );
    }

    #[test]
    fn on_disk_targets_match_the_handshake() {
        check("targets.yaml", &render_targets_yaml());
    }

    #[test]
    fn on_disk_schemas_match_the_handshake() {
        check("schemas.yaml", &render_schemas_yaml());
    }

    #[test]
    fn every_schema_is_valid_and_identity_less() {
        for spec in &TARGETS {
            let schema = spec.schema();
            assert!(
                schema.identity.is_empty(),
                "ADR-0020: {} must declare no identity",
                schema.id
            );
            schema
                .to_schema()
                .expect("schema accepted by the protocol crate");
        }
    }
}
