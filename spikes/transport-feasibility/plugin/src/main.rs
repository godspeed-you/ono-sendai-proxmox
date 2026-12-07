//! DISPOSABLE FEASIBILITY SPIKE — a KUANG/11 component that reads four PVE API paths through
//! either `local-pvesh` (host `process.exec`) or `https-api` (host `network.connect` + TLS and
//! HTTP inside the component). Not production code: no instance model, no real schemas, no
//! spatial contribution. Options such as `--program` and `--method` exist only so the spike can
//! demonstrate host- and plugin-side refusals.

use std::io::{Read, Write};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ono_kuang_protocol::{
    Answer, CommandContribution, KuangError, KuangErrorCode, ParameterContribution,
    SchemaContribution, SchemaFieldContribution, TargetContribution,
};
use ono_kuang_sdk::{Ctx, EmitError, Outcome, Plugin};
use ono_value::{Provenance, RecordValue, Value};
use serde_json::{Value as Json, json};
use spike_common::{Framing, Normalized, Token};

const PACKAGE: &str = "io.github.godspeed-you.pvespike";
const OBS: &str = "io.github.godspeed-you.pvespike.observation/1";

fn main() {
    Plugin::new(PACKAGE, "0.0.0")
        .kuang_api(">=11.2 <12")
        .contribute_schema(obs_schema())
        .contribute_target(TargetContribution {
            name: "pvespike-observation".into(),
            schema: OBS.into(),
            summary: "Spike observations (not a product target).".into(),
            identity_doc: "Spike only: `locator` within one backend answer.".into(),
            options: Vec::new(),
            answer: Answer::Bounded,
            roles: Vec::new(),
            parent: None,
        })
        .contribute_command(command(
            "pvesh-get",
            &["process.exec"],
            vec![
                opt("path", "string", "Allowlisted API path.", None),
                opt("program", "string", "Spike only: the program to start (broker-scoped).", Some(json!("/usr/bin/pvesh"))),
                opt("timeout_ms", "int", "Plugin-side deadline.", Some(json!(5000))),
                opt("max_bytes", "int", "Plugin-side output ceiling.", Some(json!(16_777_216))),
            ],
        ))
        .contribute_command(command(
            "https-get",
            &["network.connect", "filesystem.read"],
            vec![
                opt("host", "string", "API host.", None),
                opt("port", "int", "API port.", Some(json!(8006))),
                opt("path", "string", "Allowlisted API path.", None),
                opt("ca_file", "string", "PEM CA bundle for this instance.", None),
                opt("token_file", "string", "File holding USER@REALM!TOKENID=SECRET.", None),
                opt("method", "string", "Spike only: proves the plugin-side GET-only rule.", Some(json!("GET"))),
                opt("timeout_ms", "int", "Plugin-side deadline.", Some(json!(5000))),
                opt("max_bytes", "int", "Plugin-side body ceiling.", Some(json!(16_777_216))),
            ],
        ))
        .command(&format!("{PACKAGE}.command.pvesh-get"), pvesh_get)
        .provider("pvespike-observation", provide_observations)
        .command(&format!("{PACKAGE}.command.https-get"), https_get)
        .run();
}

// --- local-pvesh ---------------------------------------------------------------------------

fn pvesh_get(ctx: &mut Ctx<'_>) -> Outcome {
    let path = match spike_common::check_path(&text(ctx, "path", "")) {
        Ok(path) => path,
        Err(refusal) => return refuse(KuangErrorCode::ContributionRefused, refusal.to_string()),
    };
    let program = text(ctx, "program", "/usr/bin/pvesh");
    let timeout = Duration::from_millis(int(ctx, "timeout_ms", 5000));
    let max_bytes = usize::try_from(int(ctx, "max_bytes", 16_777_216)).unwrap_or(usize::MAX);
    pvesh_read(ctx, path, &program, timeout, max_bytes)
}

/// Spike C: the target provider the host calls to (re-)enumerate places. The host passes no
/// options on re-resolution, so the route and program are fixed here.
const SPIKE_C_PROGRAM: &str = "/tmp/pvespike-c/mock-pvesh";

fn provide_observations(ctx: &mut Ctx<'_>) -> Outcome {
    pvesh_read(ctx, "/cluster/resources", SPIKE_C_PROGRAM, Duration::from_millis(5000), 16_777_216)
}

fn pvesh_read(ctx: &mut Ctx<'_>, path: &'static str, program: &str, timeout: Duration, max_bytes: usize) -> Outcome {
    let started = Instant::now();
    let exec = match ctx.host_call(
        "process.exec",
        json!({"program": program, "arguments": spike_common::pvesh_argv(path), "stdin": null, "environment": {"LC_ALL": "C"}}),
    ) {
        Ok(answer) => answer,
        Err(error) => return Outcome::Failed(error),
    };
    let Some(handle) = exec.get("handle").and_then(Json::as_u64) else {
        return refuse(KuangErrorCode::RuntimeProtocolViolation, "process.exec answered no handle".into());
    };
    let mut stdout = Vec::new();
    let mut stderr_bytes = 0usize;
    let mut exited: Option<Json> = None;
    loop {
        if ctx.cancelled() {
            let _ = ctx.host_call("streams.cancel", json!({"handle": handle}));
            return Outcome::Cancelled;
        }
        if started.elapsed() > timeout {
            let _ = ctx.host_call("streams.cancel", json!({"handle": handle}));
            return refuse(KuangErrorCode::RuntimeTimeout, format!("pvesh did not finish within {} ms; stream cancelled", timeout.as_millis()));
        }
        let next = match ctx.host_call("streams.next", json!({"handle": handle, "max": 64, "deadline": 0.2})) {
            Ok(next) => next,
            Err(error) => return Outcome::Failed(error),
        };
        for value in next.get("values").and_then(Json::as_array).into_iter().flatten() {
            if let Some(code) = value.get("exited") {
                exited = Some(code.clone());
            }
            match (value.get("stream").and_then(Json::as_str), value.get("line").and_then(Json::as_str)) {
                (Some("stdout"), Some(line)) => {
                    stdout.extend_from_slice(line.as_bytes());
                    stdout.push(b'\n');
                }
                (Some("stderr"), Some(line)) => stderr_bytes += line.len() + 1,
                _ => {}
            }
        }
        if stdout.len() > max_bytes {
            let _ = ctx.host_call("streams.cancel", json!({"handle": handle}));
            return refuse(KuangErrorCode::RuntimeBackpressureFailure, format!("pvesh output exceeded {max_bytes} bytes; stream cancelled, no partial result emitted"));
        }
        if next.get("complete").and_then(Json::as_bool) == Some(true) || exited.is_some() {
            break;
        }
    }
    if exited != Some(json!(0)) {
        // stderr is counted, never echoed: it is untrusted text from outside the plugin.
        return refuse(KuangErrorCode::RuntimeTrap, format!("pvesh exited with {exited:?} ({stderr_bytes} bytes on stderr, not shown)"));
    }
    emit_normalized(ctx, "local-pvesh", &format!("pvesh get {path}"), path, Framing::Pvesh, &stdout)
}

// --- https-api -----------------------------------------------------------------------------

fn https_get(ctx: &mut Ctx<'_>) -> Outcome {
    if let Err(refusal) = spike_common::check_method(&text(ctx, "method", "GET")) {
        return refuse(KuangErrorCode::ContributionRefused, refusal.to_string());
    }
    let path = match spike_common::check_path(&text(ctx, "path", "")) {
        Ok(path) => path,
        Err(refusal) => return refuse(KuangErrorCode::ContributionRefused, refusal.to_string()),
    };
    let host = text(ctx, "host", "");
    if host.is_empty() || !host.chars().all(|c| c.is_ascii_alphanumeric() || ".-".contains(c)) {
        return refuse(KuangErrorCode::ContributionRefused, spike_common::Refusal::HostMalformed.to_string());
    }
    let port = int(ctx, "port", 8006);
    let timeout = Duration::from_millis(int(ctx, "timeout_ms", 5000));
    let max_bytes = usize::try_from(int(ctx, "max_bytes", 16_777_216)).unwrap_or(usize::MAX);
    let started = Instant::now();

    let ca = match read_file(ctx, &text(ctx, "ca_file", "")) {
        Ok(bytes) => bytes,
        Err(error) => return Outcome::Failed(error),
    };
    let token_bytes = match read_file(ctx, &text(ctx, "token_file", "")) {
        Ok(bytes) => bytes,
        Err(error) => return Outcome::Failed(error),
    };
    let token = match Token::parse(&token_bytes) {
        Ok(token) => token,
        Err(refusal) => return refuse(KuangErrorCode::ContributionRefused, refusal.to_string()),
    };
    drop(token_bytes);

    let mut roots = rustls::RootCertStore::empty();
    use rustls_pki_types::pem::PemObject;
    for cert in rustls_pki_types::CertificateDer::pem_slice_iter(&ca) {
        match cert {
            Ok(cert) => {
                if roots.add(cert).is_err() {
                    return refuse(KuangErrorCode::ContributionRefused, "CA file holds a certificate rustls rejects".into());
                }
            }
            Err(_) => return refuse(KuangErrorCode::ContributionRefused, "CA file is not PEM".into()),
        }
    }
    if roots.is_empty() {
        return refuse(KuangErrorCode::ContributionRefused, "CA file holds no certificate; there is no insecure mode".into());
    }
    let config = match rustls::ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()
    {
        Ok(builder) => builder.with_root_certificates(roots).with_no_client_auth(),
        Err(_) => return refuse(KuangErrorCode::RuntimeTrap, "TLS configuration failed".into()),
    };
    let Ok(server_name) = rustls_pki_types::ServerName::try_from(host.clone()) else {
        return refuse(KuangErrorCode::ContributionRefused, "host is not a valid TLS server name".into());
    };
    let mut tls = match rustls::ClientConnection::new(Arc::new(config), server_name) {
        Ok(tls) => tls,
        Err(_) => return refuse(KuangErrorCode::RuntimeTrap, "TLS client could not start".into()),
    };

    let conn = match ctx.host_call("network.connect", json!({"host": host, "port": port, "protocol": "tcp"})) {
        Ok(conn) => conn,
        Err(error) => return Outcome::Failed(error),
    };
    let Some(handle) = conn.get("handle").and_then(Json::as_u64) else {
        return refuse(KuangErrorCode::RuntimeProtocolViolation, "network.connect answered no handle".into());
    };
    let request = spike_common::build_get(&format!("{host}:{port}"), path, &token);
    drop(token);
    let mut request_sent = false;
    let mut plaintext = Vec::new();
    let mut eof = false;
    let mut stream_done = false;
    let result = loop {
        if ctx.cancelled() {
            break Err(Outcome::Cancelled);
        }
        if started.elapsed() > timeout {
            break Err(refuse(KuangErrorCode::RuntimeTimeout, format!("no complete answer within {} ms", timeout.as_millis())));
        }
        if !request_sent && !tls.is_handshaking() {
            if tls.writer().write_all(&request).is_err() {
                break Err(refuse(KuangErrorCode::RuntimeTrap, "TLS write failed".into()));
            }
            request_sent = true;
        }
        while tls.wants_write() {
            let mut out = Vec::new();
            if tls.write_tls(&mut out).is_err() {
                break;
            }
            if let Err(error) = ctx.host_call("streams.emit", json!({"handle": handle, "values": [{"$bytes": hex(&out)}]})) {
                return Outcome::Failed(error);
            }
        }
        if eof {
            break Ok(());
        }
        let next = match ctx.host_call("streams.next", json!({"handle": handle, "max": 16, "deadline": 0.2})) {
            Ok(next) => next,
            Err(error) => return Outcome::Failed(error),
        };
        for value in next.get("values").and_then(Json::as_array).into_iter().flatten() {
            let Some(bytes) = value.get("bytes").and_then(|b| b.get("$bytes")).and_then(Json::as_str).and_then(unhex) else {
                continue;
            };
            let mut slice = &bytes[..];
            while !slice.is_empty() {
                if tls.read_tls(&mut slice).is_err() {
                    return refuse(KuangErrorCode::RuntimeTrap, "TLS read failed".into());
                }
                if let Err(error) = tls.process_new_packets() {
                    // Certificate, hostname and protocol failures end here: nothing is retried
                    // and no weaker mode exists.
                    return refuse(KuangErrorCode::ContributionRefused, format!("TLS refused: {error}"));
                }
                // Drain decrypted bytes after every record so rustls' plaintext buffer never
                // fills and refuses further input.
                drain(&mut tls, &mut plaintext, &mut eof);
                if plaintext.len() > max_bytes + 65_536 {
                    break;
                }
            }
        }
        if next.get("complete").and_then(Json::as_bool) == Some(true) {
            // The host removes a completed stream's handle; closing it afterwards would be a
            // protocol violation that quarantines the instance (observed in this spike).
            stream_done = true;
            let _ = tls.read_tls(&mut &[][..]);
            if let Err(error) = tls.process_new_packets() {
                return refuse(KuangErrorCode::ContributionRefused, format!("TLS refused: {error}"));
            }
            eof = true;
        }
        drain(&mut tls, &mut plaintext, &mut eof);
        if plaintext.len() > max_bytes + 65_536 {
            break Err(refuse(KuangErrorCode::RuntimeBackpressureFailure, format!("answer exceeded {max_bytes} bytes")));
        }
        if request_sent && spike_common::parse_response(&plaintext, max_bytes).is_ok() {
            break Ok(());
        }
    };
    if !stream_done {
        let _ = ctx.host_call("network.close", json!({"connection": handle}));
    }
    if let Err(outcome) = result {
        return outcome;
    }
    let response = match spike_common::parse_response(&plaintext, max_bytes) {
        Ok(response) => response,
        Err(error) => return refuse(KuangErrorCode::RuntimeSchemaViolation, format!("HTTP answer unusable: {error:?}")),
    };
    match response.status {
        200 => emit_normalized(ctx, "https-api", &format!("GET /api2/json{path}"), path, Framing::RestEnvelope, &response.body),
        401 => refuse(KuangErrorCode::PermissionDenied, "PVE answered 401 (authentication failed); not retried".into()),
        403 => refuse(KuangErrorCode::PermissionDenied, "PVE answered 403 (authorization denied); not retried".into()),
        status => refuse(KuangErrorCode::RuntimeTrap, format!("PVE answered HTTP {status}")),
    }
}

fn drain(tls: &mut rustls::ClientConnection, plaintext: &mut Vec<u8>, eof: &mut bool) {
    let mut buf = [0u8; 16 * 1024];
    loop {
        match tls.reader().read(&mut buf) {
            Ok(0) => {
                *eof = true;
                return;
            }
            Ok(n) => plaintext.extend_from_slice(&buf[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return,
            Err(_) => {
                *eof = true;
                return;
            }
        }
    }
}

// --- shared --------------------------------------------------------------------------------

fn emit_normalized(ctx: &mut Ctx<'_>, backend: &str, source: &str, path: &str, framing: Framing, bytes: &[u8]) -> Outcome {
    let normalized: Normalized = match spike_common::normalize(path, framing, bytes) {
        Ok(normalized) => normalized,
        Err(why) => return refuse(KuangErrorCode::RuntimeSchemaViolation, format!("answer is not usable: {why}; no empty result is emitted")),
    };
    let obs = Arc::new(obs_schema().to_schema().expect("valid spike schema"));
    for row in &normalized.rows {
        if let Err(outcome) = emit(ctx, observation(&obs, row, backend, source)) {
            return outcome;
        }
    }
    // The summary travels as one more observation of kind `report`, so the command's declared
    // output type holds for every value it emits.
    let summary = spike_common::Row {
        kind: "report".into(),
        locator: source.into(),
        vmid: None,
        node: None,
        name: Some(format!("rows={} unknown_types={} invalid_rows={} bytes={}", normalized.rows.len(), normalized.unknown_types, normalized.invalid_rows, bytes.len())),
        status: None,
    };
    if let Err(outcome) = emit(ctx, observation(&obs, &summary, backend, source)) {
        return outcome;
    }
    Outcome::Completed
}

fn observation(obs: &Arc<ono_value::Schema>, row: &spike_common::Row, backend: &str, source: &str) -> Value {
    let opt_s = |v: &Option<String>| v.as_ref().map_or(Value::Null, |s| Value::String(s.as_str().into()));
    let record = RecordValue::builder(Arc::clone(obs), Provenance::local("plugin-self", obs.id().clone()))
        .set("kind", Value::String(row.kind.as_str().into()))
        .and_then(|b| b.set("locator", Value::String(row.locator.as_str().into())))
        .and_then(|b| b.set("vmid", row.vmid.map_or(Value::Null, |v| Value::Int(i128::from(v)))))
        .and_then(|b| b.set("node", opt_s(&row.node)))
        .and_then(|b| b.set("name", opt_s(&row.name)))
        .and_then(|b| b.set("status", opt_s(&row.status)))
        .and_then(|b| b.set("backend", Value::String(backend.into())))
        .and_then(|b| b.set("source", Value::String(source.into())))
        .and_then(|b| b.set("coverage", Value::String("visible-to-credential".into())))
        .expect("spike fields exist")
        .build();
    Value::Record(Arc::new(record))
}

fn emit(ctx: &mut Ctx<'_>, value: Value) -> Result<(), Outcome> {
    match ctx.emit(&value) {
        Ok(()) => Ok(()),
        Err(EmitError::Refused(error)) => Err(Outcome::Failed(*error)),
        Err(_) => Err(Outcome::Cancelled),
    }
}

fn read_file(ctx: &mut Ctx<'_>, path: &str) -> Result<Vec<u8>, ono_kuang_protocol::WireError> {
    // `filesystem.read` answers `{"content": {"$bytes": "<hex>"}}` (core supervisor, v0.8.0).
    let answer = ctx.host_call("filesystem.read", json!({"path": path, "offset": null, "length": 65_536}))?;
    answer
        .get("content")
        .and_then(|content| content.get("$bytes"))
        .and_then(Json::as_str)
        .and_then(unhex)
        .ok_or_else(|| KuangError::new(KuangErrorCode::RuntimeProtocolViolation, "filesystem.read answered an unexpected shape").into())
}

fn refuse(code: KuangErrorCode, message: String) -> Outcome {
    Outcome::Failed(KuangError::new(code, message).into())
}

fn text(ctx: &Ctx<'_>, name: &str, default: &str) -> String {
    ctx.arguments().get(name).and_then(Json::as_str).unwrap_or(default).to_owned()
}

fn int(ctx: &Ctx<'_>, name: &str, default: u64) -> u64 {
    ctx.arguments().get(name).and_then(Json::as_u64).unwrap_or(default)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    (0..text.len()).step_by(2).map(|i| text.get(i..i + 2).and_then(|h| u8::from_str_radix(h, 16).ok())).collect()
}

fn opt(name: &str, ty: &str, doc: &str, default: Option<Json>) -> ParameterContribution {
    ParameterContribution { name: name.into(), declared_type: ty.into(), doc: doc.into(), repeatable: false, optional_value: false, default }
}

fn command(suffix: &str, capabilities: &[&str], options: Vec<ParameterContribution>) -> CommandContribution {
    CommandContribution {
        id: format!("{PACKAGE}.command.{suffix}"),
        verb: "get".into(),
        target: "pvespike-observation".into(),
        summary: format!("Spike: {suffix} (feasibility only)."),
        input: None,
        output: format!("stream<{OBS}>"),
        capabilities: capabilities.iter().map(|c| (*c).to_owned()).collect(),
        argument_mode: "expression".into(),
        selectors: Vec::new(),
        options,
        // `process.exec` and `network.connect` carry risk `mutate`; a command may not declare
        // less than its capabilities carry (K11P §6.6, ADR-1000) — even a read-only one.
        risk: Some("mutate".into()),
        examples: Vec::new(),
        action: None,
    }
}

fn field(name: &str, ty: &str, nullable: bool) -> SchemaFieldContribution {
    SchemaFieldContribution { name: name.into(), field_type: ty.into(), required: !nullable, nullable }
}

fn obs_schema() -> SchemaContribution {
    SchemaContribution {
        id: OBS.into(),
        name: "PveSpikeObservation".into(),
        summary: "Spike observation.".into(),
        // Feature `no-identity` (Spike C): a schema without identity fields, so the host does not
        // turn the target into a kind of place (core session.rs: "stays a `get` and no more").
        identity: if cfg!(feature = "no-identity") { Vec::new() } else { vec!["locator".into()] },
        fields: vec![
            field("kind", "string", false),
            field("locator", "string", false),
            field("vmid", "int", true),
            field("node", "string", true),
            field("name", "string", true),
            field("status", "string", true),
            field("backend", "string", false),
            field("source", "string", false),
            field("coverage", "string", false),
        ],
    }
}
