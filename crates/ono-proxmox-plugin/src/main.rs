//! `io.github.godspeed-you.proxmox` — Proxmox VE as typed Ono values, read-only, over the
//! `https-api` backend, as a T2 KUANG/11 wasm-component (SPEC v0.1.0, frozen at `4558756`).

mod contributions;
mod emit;
mod errors;
mod host;
mod provider;

use ono_kuang_sdk::Plugin;

fn main() {
    let mut plugin = Plugin::new(contributions::PACKAGE, env!("CARGO_PKG_VERSION"))
        .kuang_api(">=11.3 <12")
        .concurrent_invocations(2);
    for spec in &contributions::TARGETS {
        let target = spec.target;
        plugin = plugin
            .contribute_schema(spec.schema())
            .contribute_target(spec.contribution())
            .provider(target.name(), move |ctx| provider::answer(ctx, target));
    }
    plugin.run();
}
