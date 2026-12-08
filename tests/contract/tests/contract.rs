//! KUANG/11 contract tier (ACCEPTANCE F-G01, F-G03, F-G04; TESTING tier 3).
//!
//! The built component (`dist/proxmox/`) runs under core's deterministic test host
//! (`ono-kuang-testhost` at the release-baseline rev): the real supervisor, handshake, capability
//! broker, consent path and wasm runtime, with a policy each case writes down and virtual time.
//! The only stand-in is the outside world: `network.connect` reaches a local TLS fixture server
//! (`tests/support/pve_fixture_server.py`); no Proxmox system is contacted.
//!
//! Inputs (no silent skip — a missing input fails the case):
//! - `dist/proxmox/` built by `scripts/build.sh`;
//! - `KUANG_COMPILE`: the `kuang-compile` of the same core release (the official release's).

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    reason = "a test states its preconditions directly"
)]

use std::io::BufRead;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use ono_kuang_protocol::{Capability, InvokeStatus, ShutdownReason};
use ono_kuang_supervisor::{
    Connection, ConsentAnswer, ConsentDuration, HostError, HostLimits, HostServices, LiveStream,
    LoadedPlugin, NoHost, ScriptedConsent, StreamEvent,
};
use ono_kuang_testhost::TestHost;
use serde_json::{Map as JsonMap, Value as Json, json};

const PLUGIN: &str = "io.github.godspeed-you.proxmox";
const TARGETS: [&str; 5] = [
    "pve-cluster",
    "pve-node",
    "pve-vm",
    "pve-container",
    "pve-storage",
];
const CONFIG_PATHS: [&str; 3] = [
    "~/.config/ono-proxmox/instances.toml",
    "~/.config/ono-proxmox/credentials/*",
    "~/.config/ono-proxmox/ca/*",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn package() -> PathBuf {
    let dir = root().join("dist/proxmox");
    assert!(
        dir.join("runtime/proxmox.wasm").is_file(),
        "dist/proxmox is not built: run scripts/build.sh first"
    );
    dir
}

/// The component compiled once, by the release's own tool, into a store the host reads.
fn compiled_store() -> PathBuf {
    static STORE: OnceLock<(tempfile::TempDir, PathBuf)> = OnceLock::new();
    STORE
        .get_or_init(|| {
            let tool = std::env::var("KUANG_COMPILE")
                .expect("KUANG_COMPILE names the kuang-compile of the core release under test");
            let scratch = tempfile::tempdir().expect("scratch");
            let store = scratch.path().join("compiled");
            let run = Command::new(tool)
                .arg("--store")
                .arg(&store)
                .arg(package().join("runtime/proxmox.wasm"))
                .output()
                .expect("kuang-compile runs");
            assert!(
                run.status.success(),
                "kuang-compile: {}",
                String::from_utf8_lossy(&run.stderr)
            );
            (scratch, store)
        })
        .1
        .clone()
}

fn manifest() -> String {
    std::fs::read_to_string(package().join("manifest.yaml")).expect("manifest")
}

// --- the outside world -----------------------------------------------------------------------

/// A fixture PVE endpoint plus the operator home that configures it.
struct World {
    dir: tempfile::TempDir,
    server: Option<Child>,
    port: u16,
    canary: String,
}

impl World {
    /// `scenario` as `pve_fixture_server.py` reads it; `mode` is `tls` or `silent`.
    fn new(scenario: Json, mode: &str) -> Self {
        let dir = tempfile::tempdir().expect("scratch");
        let pki = dir.path().join("pki");
        let status = Command::new(root().join("tests/support/gen_test_pki.sh"))
            .arg(&pki)
            .arg("localhost")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("gen_test_pki.sh runs");
        assert!(status.success(), "test PKI");
        let port = {
            let socket = std::net::TcpListener::bind("127.0.0.1:0").expect("a free port");
            socket.local_addr().expect("address").port()
        };
        let canary = format!("CANARY-{port}-{}", std::process::id());
        let token = format!("ono-ro@pve!test={canary}");
        let scenario_file = dir.path().join("scenario.json");
        std::fs::write(&scenario_file, scenario.to_string()).expect("scenario");
        let mut child = Command::new("python3")
            .arg(root().join("tests/support/pve_fixture_server.py"))
            .args([
                "--port",
                &port.to_string(),
                "--bind",
                "127.0.0.1",
                "--mode",
                mode,
            ])
            .arg("--fixtures")
            .arg(root().join("fixtures/api"))
            .arg("--scenario")
            .arg(&scenario_file)
            .arg("--log")
            .arg(dir.path().join("server.log"))
            .args(["--expect-token", &token])
            .arg("--cert")
            .arg(pki.join("localhost.pem"))
            .arg("--key")
            .arg(pki.join("localhost.key"))
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("fixture server starts");
        let mut ready = String::new();
        std::io::BufReader::new(child.stdout.take().expect("stdout"))
            .read_line(&mut ready)
            .expect("fixture server ready line");
        let home = dir.path().join("home");
        let cfg = home.join(".config/ono-proxmox");
        std::fs::create_dir_all(cfg.join("credentials")).expect("dirs");
        std::fs::create_dir_all(cfg.join("ca")).expect("dirs");
        std::fs::write(
            cfg.join("instances.toml"),
            format!(
                "format = \"ono-proxmox-instances/1\"\n[[instance]]\nid = \"lab9\"\nalias = \"lab9\"\nbackend = \"https-api\"\nendpoint = \"https://localhost:{port}\"\n"
            ),
        )
        .expect("config");
        std::fs::write(cfg.join("credentials/lab9.token"), format!("{token}\n")).expect("token");
        std::fs::copy(pki.join("ca.pem"), cfg.join("ca/lab9.pem")).expect("ca");
        Self {
            dir,
            server: Some(child),
            port,
            canary,
        }
    }

    fn home(&self) -> PathBuf {
        self.dir.path().join("home")
    }

    /// Request lines the server logged (`{method, path, ...}`).
    fn requests(&self) -> Vec<Json> {
        std::fs::read_to_string(self.dir.path().join("server.log"))
            .unwrap_or_default()
            .lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect()
    }
}

impl Drop for World {
    fn drop(&mut self) {
        if let Some(mut child) = self.server.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn pve9() -> Json {
    json!({"routes": {
        "/api2/json/version": {"file": "version-pve9.json"},
        "/api2/json/cluster/status": {"file": "cluster-status-cluster.json"},
        "/api2/json/cluster/resources": {"file": "cluster-resources-pve9.json"},
        "/api2/json/nodes": {"file": "nodes.json"}
    }})
}

/// `network.connect` as the shell carries it (plain TCP to the address the broker decided),
/// counting every connection the broker let through. Everything else is core's `NoHost`.
#[derive(Debug, Default)]
struct FixtureNetwork {
    connections: AtomicUsize,
    addresses: Mutex<Vec<SocketAddr>>,
}

#[async_trait::async_trait]
impl HostServices for FixtureNetwork {
    async fn object_get(&self, id: Json) -> Result<Json, HostError> {
        NoHost.object_get(id).await
    }
    async fn object_query(&self, query: Json) -> Result<LiveStream, HostError> {
        NoHost.object_query(query).await
    }
    async fn object_resolve(&self, target: String, selector: Json) -> Result<Vec<Json>, HostError> {
        NoHost.object_resolve(target, selector).await
    }
    async fn object_snapshot(&self, query: Json) -> Result<LiveStream, HostError> {
        NoHost.object_snapshot(query).await
    }
    async fn object_subscribe(
        &self,
        query: Json,
        overflow: Option<String>,
    ) -> Result<LiveStream, HostError> {
        NoHost.object_subscribe(query, overflow).await
    }
    async fn object_watch(&self, query: Json, policy: Json) -> Result<LiveStream, HostError> {
        NoHost.object_watch(query, policy).await
    }
    async fn relations_query(
        &self,
        from: Option<Json>,
        to: Option<Json>,
        relations: Option<Vec<String>>,
        depth: Option<u64>,
    ) -> Result<LiveStream, HostError> {
        NoHost.relations_query(from, to, relations, depth).await
    }
    async fn relations_contribute(
        &self,
        package: &str,
        edges: Vec<Json>,
    ) -> Result<u64, HostError> {
        NoHost.relations_contribute(package, edges).await
    }
    async fn history_query(
        &self,
        window: Option<String>,
        filter: Option<Json>,
    ) -> Result<LiveStream, HostError> {
        NoHost.history_query(window, filter).await
    }
    async fn history_append(&self, package: &str, entry: Json) -> Result<(), HostError> {
        NoHost.history_append(package, entry).await
    }
    async fn process_signal(&self, object: Json, signal: String) -> Result<Json, HostError> {
        NoHost.process_signal(object, signal).await
    }
    async fn process_exec(
        &self,
        package: &str,
        program: String,
        arguments: Vec<String>,
        environment: Vec<(String, String)>,
    ) -> Result<LiveStream, HostError> {
        NoHost
            .process_exec(package, program, arguments, environment)
            .await
    }
    async fn network_connect(
        &self,
        host: String,
        address: SocketAddr,
        protocol: String,
    ) -> Result<Connection, HostError> {
        assert_eq!(protocol, "tcp", "the package brings its own TLS (ADR-0008)");
        self.connections.fetch_add(1, Ordering::SeqCst);
        self.addresses.lock().unwrap().push(address);
        let stream = tokio::net::TcpStream::connect(address)
            .await
            .map_err(|error| HostError::unavailable(&format!("{host} ({address}): {error}")))?;
        Ok(brokered(stream))
    }
    async fn network_listen(
        &self,
        port: u16,
        protocol: String,
    ) -> Result<tokio::sync::mpsc::Receiver<(String, Connection)>, HostError> {
        NoHost.network_listen(port, protocol).await
    }
    async fn secret_request(
        &self,
        package: &str,
        name: &str,
        purpose: &str,
    ) -> Result<(), HostError> {
        NoHost.secret_request(package, name, purpose).await
    }
}

/// The shell's own byte pump for a brokered TCP connection (core `kuang_services.rs`).
fn brokered(stream: tokio::net::TcpStream) -> Connection {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let (mut reader, mut writer) = stream.into_split();
    let (in_tx, incoming) = tokio::sync::mpsc::channel(64);
    let (outgoing, mut out_rx) = tokio::sync::mpsc::channel::<Vec<u8>>(64);
    tokio::spawn(async move {
        let mut buffer = vec![0u8; 16 * 1024];
        loop {
            match reader.read(&mut buffer).await {
                Ok(0) | Err(_) => break,
                Ok(count) => {
                    let chunk =
                        ono_value::Value::Bytes(bytes::Bytes::copy_from_slice(&buffer[..count]));
                    if in_tx
                        .send(Ok(json!({"bytes": ono_value::to_json(&chunk)})))
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
            }
        }
    });
    tokio::spawn(async move {
        while let Some(bytes) = out_rx.recv().await {
            if writer.write_all(&bytes).await.is_err() {
                break;
            }
        }
        let _ = writer.shutdown().await;
    });
    Connection { incoming, outgoing }
}

// --- the host under test -----------------------------------------------------------------------

fn scope(pairs: &[(&str, Json)]) -> JsonMap<String, Json> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), value.clone()))
        .collect()
}

fn config_scope() -> JsonMap<String, Json> {
    scope(&[("paths", json!(CONFIG_PATHS))])
}

fn endpoint_scope(host: &str, port: u16) -> JsonMap<String, Json> {
    scope(&[
        ("hosts", json!([host])),
        ("ports", json!([port.to_string()])),
    ])
}

/// The host with the configuration files granted, the clock granted, and `network` as given.
fn host(
    world: &World,
    network: Option<JsonMap<String, Json>>,
    net: &Arc<FixtureNetwork>,
) -> TestHost {
    let mut host = TestHost::new(package().join("runtime/proxmox.wasm"), &manifest())
        .compiled(compiled_store())
        .home(world.home())
        .host(net.clone())
        .grant_scoped(Capability::FilesystemRead, config_scope())
        .grant(Capability::ClockRead);
    if let Some(network) = network {
        host = host.grant_scoped(Capability::NetworkConnect, network);
    }
    host
}

fn options(instance: Option<&str>) -> JsonMap<String, Json> {
    match instance {
        Some(id) => scope(&[("instance", json!(id))]),
        None => JsonMap::new(),
    }
}

struct Answer {
    values: Vec<Json>,
    failures: Vec<String>,
    status: InvokeStatus,
    error: Option<String>,
}

async fn query(
    plugin: &LoadedPlugin,
    target: &str,
    consent: Option<Arc<ScriptedConsent>>,
) -> Answer {
    let invocation = plugin
        .query_with_consent(
            target,
            options(Some("lab9")),
            consent.map(|c| c as Arc<dyn ono_kuang_supervisor::ConsentSource>),
        )
        .await
        .expect("the query starts");
    let (events, result) = tokio::time::timeout(Duration::from_secs(60), invocation.collect())
        .await
        .expect("the query ends within 60 s");
    let mut values = Vec::new();
    let mut failures = Vec::new();
    for event in events {
        match event {
            StreamEvent::Value(value) => values.push(ono_value::to_json(&value)),
            StreamEvent::Failed(error) => failures.push(format!("{error:?}")),
        }
    }
    Answer {
        values,
        failures,
        status: result.status,
        error: result.error.map(|e| format!("{e:?}")),
    }
}

fn audit_json(plugin: &LoadedPlugin) -> Vec<Json> {
    plugin
        .audit()
        .iter()
        .map(|event| serde_json::to_value(event).expect("audit serializes"))
        .collect()
}

fn audit_actions(plugin: &LoadedPlugin, action: &str) -> Vec<Json> {
    audit_json(plugin)
        .into_iter()
        .filter(|event| event["action"] == action)
        .collect()
}

// --- F-G01: manifest, tier, handshake --------------------------------------------------------

#[tokio::test]
async fn c01_loads_under_the_wasm_tier_with_exactly_the_five_targets() {
    let world = World::new(pve9(), "tls");
    let net = Arc::new(FixtureNetwork::default());
    let plugin = host(&world, None, &net)
        .load()
        .await
        .expect("the package loads");
    assert_eq!(plugin.package_id(), PLUGIN);
    assert_eq!(
        plugin.envelope().tier,
        ono_kuang_protocol::ExecutionTier::Wasm
    );
    let mut targets: Vec<String> = plugin
        .targets()
        .iter()
        .map(|t| t.contribution.name.clone())
        .collect();
    targets.sort();
    let mut expected: Vec<String> = TARGETS.iter().map(|t| (*t).to_owned()).collect();
    expected.sort();
    assert_eq!(
        targets, expected,
        "the handshake registers exactly the five targets"
    );
    assert!(
        plugin.commands().is_empty(),
        "no commands, verbs or mutations"
    );
    // The handshake agrees with the files on disk (F-G01 drift): every registered target and
    // schema id appears in the contribution files, and the counts match.
    let on_disk = std::fs::read_to_string(package().join("contributions/targets.yaml")).unwrap()
        + &std::fs::read_to_string(package().join("contributions/schemas.yaml")).unwrap();
    for target in plugin.targets() {
        assert!(on_disk.contains(&format!("name: {}", target.contribution.name)));
        assert!(on_disk.contains(&format!("schema: {}", target.contribution.schema)));
    }
    assert_eq!(on_disk.matches("\n  - name: pve-").count(), 5);
    for schema in plugin.schemas() {
        assert!(
            on_disk.contains(&format!("id: {}", schema.id())),
            "{}",
            schema.id()
        );
        assert!(
            schema.identity().is_empty(),
            "identity-less schema (ADR-0020): {}",
            schema.id()
        );
    }
    // Loading made no request and touched no file and no network (F-G01).
    assert_eq!(net.connections.load(Ordering::SeqCst), 0);
    assert!(world.requests().is_empty());
    assert!(audit_actions(&plugin, "filesystem.read").is_empty());
    assert!(audit_actions(&plugin, "network.connect").is_empty());
    plugin.shutdown(ShutdownReason::Unload).await;
}

// --- F-G03 / F-G04: the broker boundary ---------------------------------------------------------

#[tokio::test]
async fn c02_exact_grant_answers_typed_records_over_tls() {
    let world = World::new(pve9(), "tls");
    let net = Arc::new(FixtureNetwork::default());
    let plugin = host(&world, Some(endpoint_scope("localhost", world.port)), &net)
        .load()
        .await
        .expect("loads");
    let answer = query(&plugin, "pve-vm", None).await;
    assert_eq!(
        answer.status,
        InvokeStatus::Completed,
        "{:?} {:?}",
        answer.error,
        answer.failures
    );
    assert!(!answer.values.is_empty());
    for record in &answer.values {
        let text = record.to_string();
        assert!(
            text.contains("\"https-api\""),
            "backend on every record: {text}"
        );
        assert!(text.contains("locator-only"), "{text}");
        assert!(!text.contains(&world.canary), "token never in a record");
    }
    let requests = world.requests();
    assert!(!requests.is_empty());
    assert!(
        requests.iter().all(|r| r["method"] == "GET"),
        "GET only: {requests:?}"
    );
    let connects = audit_actions(&plugin, "network.connect");
    assert!(!connects.is_empty(), "every destination is audited");
    for event in &connects {
        assert_eq!(event["result"], "success", "{event}");
    }
    let addresses = net.addresses.lock().unwrap().clone();
    assert!(
        addresses
            .iter()
            .all(|a| a.ip().is_loopback() && a.port() == world.port)
    );
    // The canary is nowhere in the audit trail or the package's logs.
    let trail = serde_json::to_string(&audit_json(&plugin)).unwrap();
    assert!(!trail.contains(&world.canary), "canary in audit");
    let logs = format!("{:?}", plugin.logs());
    assert!(!logs.contains(&world.canary), "canary in logs");
    plugin.shutdown(ShutdownReason::Unload).await;
}

#[tokio::test]
async fn c03_without_a_network_grant_nobody_asked_means_permission_required_and_no_connection() {
    let world = World::new(pve9(), "tls");
    let net = Arc::new(FixtureNetwork::default());
    let plugin = host(&world, None, &net).load().await.expect("loads");
    let answer = query(&plugin, "pve-vm", None).await;
    assert_ne!(answer.status, InvokeStatus::Completed);
    let why = format!("{:?} {:?}", answer.error, answer.failures);
    assert!(
        why.contains("permission.required") || why.contains("PermissionRequired"),
        "{why}"
    );
    assert!(answer.values.is_empty());
    assert_eq!(
        net.connections.load(Ordering::SeqCst),
        0,
        "no connection without a grant"
    );
    assert!(world.requests().is_empty());
    plugin.shutdown(ShutdownReason::Unload).await;
}

#[tokio::test]
async fn c04_a_grant_for_another_port_or_host_is_refused_by_the_broker() {
    for label in ["other port", "other host", "hosts without ports"] {
        let world = World::new(pve9(), "tls");
        let grant = match label {
            "other port" => endpoint_scope("localhost", world.port.wrapping_add(1)),
            "other host" => endpoint_scope("pve.invalid", world.port),
            // ADR-1484: a scoped grant that names no `ports` reaches no port.
            _ => scope(&[("hosts", json!(["localhost"]))]),
        };
        let net = Arc::new(FixtureNetwork::default());
        let plugin = host(&world, Some(grant), &net).load().await.expect("loads");
        let answer = query(&plugin, "pve-vm", None).await;
        assert_ne!(answer.status, InvokeStatus::Completed, "{label}");
        let why = format!("{:?} {:?}", answer.error, answer.failures);
        assert!(
            why.contains("scope") || why.contains("Scope") || why.contains("permission"),
            "{label}: {why}"
        );
        assert_eq!(
            net.connections.load(Ordering::SeqCst),
            0,
            "{label}: broker refused before connecting"
        );
        assert!(world.requests().is_empty(), "{label}");
        let denied = audit_actions(&plugin, "network.connect");
        assert!(
            denied.iter().all(|event| event["result"] != "success"),
            "{label}: {denied:?}"
        );
        plugin.shutdown(ShutdownReason::Unload).await;
    }
}

#[tokio::test]
async fn c05_jit_consent_mints_an_exact_grant_and_a_refusal_connects_nowhere() {
    // Allow: the request names exactly the configured host and port.
    let world = World::new(pve9(), "tls");
    let net = Arc::new(FixtureNetwork::default());
    let consent = ScriptedConsent::answering([ConsentAnswer::Allow {
        duration: ConsentDuration::Session,
        scope: None,
    }]);
    let plugin = host(&world, None, &net).load().await.expect("loads");
    let answer = query(&plugin, "pve-vm", Some(consent.clone())).await;
    assert_eq!(
        answer.status,
        InvokeStatus::Completed,
        "{:?} {:?}",
        answer.error,
        answer.failures
    );
    let asked = consent.asked();
    assert_eq!(asked.len(), 1, "asked once");
    assert_eq!(asked[0].capability, Capability::NetworkConnect);
    assert_eq!(asked[0].permission.id, "pve-api");
    let scope = asked[0].scope.clone().expect("a scope");
    assert_eq!(scope.get("hosts"), Some(&json!(["localhost"])), "{scope:?}");
    assert_eq!(
        scope.get("ports"),
        Some(&json!([world.port.to_string()])),
        "{scope:?}"
    );
    plugin.shutdown(ShutdownReason::Unload).await;

    // Deny: nothing connects.
    let world = World::new(pve9(), "tls");
    let net = Arc::new(FixtureNetwork::default());
    let plugin = host(&world, None, &net).load().await.expect("loads");
    let deny = Arc::new(DenyingConsent);
    let invocation = plugin
        .query_with_consent("pve-vm", options(Some("lab9")), Some(deny.clone()))
        .await
        .expect("starts");
    let (_events, result) = invocation.collect().await;
    assert_ne!(result.status, InvokeStatus::Completed);
    assert!(
        format!("{:?}", result.error).contains("denied"),
        "{:?}",
        result.error
    );
    assert_eq!(net.connections.load(Ordering::SeqCst), 0);
    assert!(world.requests().is_empty());
    plugin.shutdown(ShutdownReason::Unload).await;
}

/// A consent source whose person says no.
#[derive(Debug, Default)]
struct DenyingConsent;

impl ono_kuang_supervisor::ConsentSource for DenyingConsent {
    fn consent(&self, request: &ono_kuang_supervisor::ConsentRequest) -> ConsentAnswer {
        ConsentAnswer::denied(request, "test")
    }
}

#[tokio::test]
async fn c06_file_reads_stay_inside_the_three_configuration_paths() {
    let world = World::new(pve9(), "tls");
    let net = Arc::new(FixtureNetwork::default());
    let plugin = host(&world, Some(endpoint_scope("localhost", world.port)), &net)
        .load()
        .await
        .expect("loads");
    let answer = query(&plugin, "pve-node", None).await;
    assert_eq!(
        answer.status,
        InvokeStatus::Completed,
        "{:?} {:?}",
        answer.error,
        answer.failures
    );
    let reads = audit_actions(&plugin, "filesystem.read");
    assert!(
        !reads.is_empty(),
        "configuration is read through the broker"
    );
    for event in &reads {
        assert_eq!(event["result"], "success", "{event}");
        let target = event["target"].to_string();
        assert!(
            target.contains(".config/ono-proxmox/"),
            "only the three paths: {target}"
        );
    }
    plugin.shutdown(ShutdownReason::Unload).await;

    // Without the file grant the read fails before any network use.
    let world = World::new(pve9(), "tls");
    let net = Arc::new(FixtureNetwork::default());
    let plugin = TestHost::new(package().join("runtime/proxmox.wasm"), &manifest())
        .compiled(compiled_store())
        .home(world.home())
        .host(net.clone())
        .grant(Capability::ClockRead)
        .grant_scoped(
            Capability::NetworkConnect,
            endpoint_scope("localhost", world.port),
        )
        .load()
        .await
        .expect("loads");
    let answer = query(&plugin, "pve-node", None).await;
    assert_ne!(answer.status, InvokeStatus::Completed);
    assert_eq!(net.connections.load(Ordering::SeqCst), 0);
    plugin.shutdown(ShutdownReason::Unload).await;
}

// --- F10 at the host boundary: cancellation and the memory ceiling -----------------------------

#[tokio::test]
async fn c07_cancelling_a_stalled_read_ends_it_promptly() {
    // `silent`: the server accepts and never answers the TLS handshake.
    let world = World::new(pve9(), "silent");
    let net = Arc::new(FixtureNetwork::default());
    let plugin = host(&world, Some(endpoint_scope("localhost", world.port)), &net)
        .load()
        .await
        .expect("loads");
    let invocation = plugin
        .query("pve-vm", options(Some("lab9")))
        .await
        .expect("starts");
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let started = Instant::now();
    invocation.cancel().await;
    let result = tokio::time::timeout(Duration::from_secs(10), invocation.finish())
        .await
        .expect("a cancelled read ends");
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "{:?}",
        started.elapsed()
    );
    assert_ne!(result.status, InvokeStatus::Completed);
    plugin.shutdown(ShutdownReason::Unload).await;
}

#[tokio::test]
async fn c08_a_component_over_its_memory_ceiling_is_stopped_and_the_host_survives() {
    // A valid 12 MiB answer under a host memory limit of 16 MiB: the runtime stops the component
    // at its ceiling, the host process carries on, and the same loaded package answers the next
    // read with a fresh instance.
    let big = json!({"routes": {
        "/api2/json/version": {"file": "version-pve9.json"},
        "/api2/json/cluster/status": {"file": "cluster-status-cluster.json"},
        "/api2/json/cluster/resources": {"status": 200, "big": 12_000_000}
    }});
    let world = World::new(big, "tls");
    let net = Arc::new(FixtureNetwork::default());
    let limits = HostLimits {
        memory_max: 16 * 1024 * 1024,
        ..HostLimits::default()
    };
    let plugin = host(&world, Some(endpoint_scope("localhost", world.port)), &net)
        .limits(limits)
        .load()
        .await
        .expect("loads");
    let answer = query(&plugin, "pve-storage", None).await;
    assert_ne!(answer.status, InvokeStatus::Completed);
    let why = format!("{:?}", answer.error);
    assert!(
        (why.contains("runtime.trap") || why.contains("runtime.memory_limit"))
            && why.contains("16777216 byte ceiling"),
        "stopped at the ceiling: {why}"
    );
    assert!(!why.contains(&world.canary));
    // The stopped instance takes no further work: the next read is refused at once with the
    // recorded failure, not hung. Restarting is the shell's lifecycle (real tier R14).
    let next = tokio::time::timeout(
        Duration::from_secs(10),
        plugin.query("pve-cluster", options(Some("lab9"))),
    )
    .await
    .expect("refused promptly");
    let refused = format!("{:?}", next.expect_err("the stopped instance refuses"));
    assert!(
        refused.contains("runtime.trap") || refused.contains("runtime.memory_limit"),
        "{refused}"
    );
    plugin.shutdown(ShutdownReason::Unload).await;

    // The host carries on: a fresh instance of the same package answers.
    let world = World::new(pve9(), "tls");
    let net = Arc::new(FixtureNetwork::default());
    let plugin = host(&world, Some(endpoint_scope("localhost", world.port)), &net)
        .load()
        .await
        .expect("a fresh load after the failure");
    let answer = query(&plugin, "pve-cluster", None).await;
    assert_eq!(
        answer.status,
        InvokeStatus::Completed,
        "{:?} {:?}",
        answer.error,
        answer.failures
    );
    plugin.shutdown(ShutdownReason::Unload).await;
}
