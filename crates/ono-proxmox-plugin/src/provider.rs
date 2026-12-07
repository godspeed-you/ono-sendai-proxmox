//! One target provider invocation (SPEC F02–F10, F15, F16).

use ono_kuang_protocol::WireError;
use ono_kuang_sdk::{Ctx, EmitError, Outcome};
use ono_provider_proxmox::config::{self, Backend as BackendKind};
use ono_provider_proxmox::service::{self, Filters, ReadError, ServiceError, Target};
use ono_provider_proxmox::{paths, token::Token};
use ono_proxmox_https::{HttpsBackend, Limits};
use serde_json::Value as Json;

use crate::emit::{self, Schemas};
use crate::errors;
use crate::host::{self, HostTransport};

pub fn answer(ctx: &mut Ctx<'_>, target: Target) -> Outcome {
    match run(ctx, target) {
        Ok(outcome) => outcome,
        Err(error) => Outcome::Failed(error),
    }
}

fn option_text(ctx: &Ctx<'_>, name: &str) -> Option<String> {
    ctx.arguments()
        .get(name)
        .and_then(Json::as_str)
        .map(str::to_owned)
}

fn run(ctx: &mut Ctx<'_>, target: Target) -> Result<Outcome, WireError> {
    let filters = Filters {
        node: option_text(ctx, "node"),
        vmid: ctx.arguments().get("vmid").and_then(Json::as_i64),
        storage: option_text(ctx, "storage"),
    };
    let requested = option_text(ctx, "instance");

    // Configuration and selection happen before any network I/O (SPEC F02).
    let text = host::read_file(ctx, paths::CONFIG)?;
    let text = String::from_utf8(text)
        .map_err(|_| errors::config(&config::ConfigError::Syntax { line: None }))?;
    let configuration = config::parse(&text).map_err(|error| errors::config(&error))?;
    let instance = configuration
        .select(requested.as_deref())
        .map_err(|error| errors::select(&error))?
        .clone();
    match instance.backend {
        BackendKind::HttpsApi => {}
    }

    let token = Token::parse(&host::read_file(ctx, &paths::token(&instance.id))?)
        .map_err(|error| errors::file("token file", &instance.id, error))?;
    let tls = ono_proxmox_https::client_config(&host::read_file(ctx, &paths::ca(&instance.id))?)
        .map_err(|error| errors::file("CA file", &instance.id, error))?;

    let result = {
        let transport = HostTransport::new(ctx);
        let mut backend = HttpsBackend::new(
            transport,
            instance.endpoint.clone(),
            tls,
            token,
            Limits::default(),
        );
        service::run(&mut backend, &instance, target, &filters, "")
    };
    let mut output = match result {
        Ok(output) => output,
        Err(ServiceError::Read {
            error: ReadError::Cancelled,
            ..
        }) => return Ok(Outcome::Cancelled),
        Err(error) => return Err(errors::service(&instance.id, error)),
    };

    // `observed_at`: the local time the answer was acquired (clock.read).
    let now = ctx.clock_now()?;
    for record in &mut output.records {
        record.common_mut().observed_at.clone_from(&now);
    }
    let schemas = Schemas::build().map_err(|error| errors::protocol(&error))?;
    // Each record is released as soon as it is emitted (SPEC F10 memory ceiling).
    let omission = output.omission.take();
    for record in output.records.drain(..) {
        let value = emit::record(&record, &schemas).map_err(|error| errors::protocol(&error))?;
        match ctx.emit(&value) {
            Ok(()) => {}
            Err(EmitError::Refused(error)) => return Err(*error),
            Err(_) => return Ok(Outcome::Cancelled),
        }
    }
    if let Some(omission) = omission {
        return Err(errors::inconclusive(
            &instance.id,
            omission.count,
            &omission.reasons,
        ));
    }
    Ok(Outcome::Completed)
}
