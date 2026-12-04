//! `tentacle-update-verify` — RELIT un flux signé comme l'app le lira : l'enveloppe
//! (`tentacle_updater::envelope`) puis le manifeste (`tentacle_core::app_update`), le MÊME
//! code. La CI l'appelle juste avant de publier et compare sa sortie à sa décision
//! (`.github/scripts/lib/desktop-feed.mjs` › `reviewProblems`).
//!
//!   tentacle-update-verify --feed stable.json --keys tentacle-2026:<base64>[,id:<base64>]
//!       [--current 1.50.0 [--current-build 1538123] --platform-key macos-arm64 [--store mac-app-store|testflight]]
//!
//! Sortie : une ligne de JSON. `{"ok":true,"manifest":{…}}` (code 0), ou
//! `{"ok":false,"code":"bad_signature"}` (code 1). Avec `--current`, `verdict` dit ce que
//! la règle ferait d'un appareil dans cette version (`block`, `insist`, `propose`, `none`) —
//! et à ce build, sur le canal `dev` (`release` : le nom de la sortie qu'il recevrait). `--store
//! testflight` : une installation de TEST d'Apple, qui compare le build que TestFlight sert.

use serde_json::{Value, json};
use tentacle_core::app_update::manifest::{Manifest, parse_manifest};
use tentacle_core::app_update::memory::DeviceMemory;
use tentacle_core::app_update::rule::{Device, FeedReading, InstallChannel, Phase, RuleInput, decide};
use tentacle_core::app_update::version::Version;
use tentacle_updater::envelope::{open_envelope, parse_keys};

fn option(args: &[String], name: &str) -> Option<String> {
    let at = args.iter().position(|arg| arg == name)?;
    args.get(at + 1).cloned()
}

fn manifest_json(manifest: &Manifest) -> Value {
    let version = |version: &Option<Version>| version.as_ref().map(ToString::to_string);
    let assets: serde_json::Map<String, Value> = manifest
        .assets
        .iter()
        .map(|(key, asset)| {
            (
                key.clone(),
                json!({ "url": asset.url, "sha256": asset.sha256, "size": asset.size }),
            )
        })
        .collect();
    let stores: serde_json::Map<String, Value> = manifest
        .stores
        .iter()
        .map(|(key, store)| {
            (
                key.clone(),
                json!({ "version": store.version.to_string(), "url": store.url, "build": store.build,
                    "minBuild": store.min_build }),
            )
        })
        .collect();
    let reason = (!manifest.reason.fr.is_empty() || !manifest.reason.en.is_empty())
        .then(|| json!({ "fr": manifest.reason.fr, "en": manifest.reason.en }));
    json!({
        "version": manifest.version.to_string(),
        "build": manifest.build,
        "channel": manifest.channel,
        "level": manifest.level.name(),
        "minVersion": version(&manifest.min_version),
        "minBuild": manifest.min_build,
        "majorSince": version(&manifest.major_since),
        "issuedAt": manifest.issued_at,
        "reason": reason,
        "notes": { "fr": manifest.notes.fr, "en": manifest.notes.en },
        "notesUrl": manifest.notes_url,
        "downloadUrl": manifest.download_url,
        "assets": assets,
        "stores": stores,
    })
}

/// Ce que la règle ferait d'un appareil dans la version donnée, copie prête, sans mémoire.
fn verdict_json(manifest: &Manifest, current: (&Version, u64), platform_key: &str, store: Option<String>) -> Value {
    let install = store.map_or(InstallChannel::SelfReplace, |store| InstallChannel::Store { store });
    let verdict = decide(&RuleInput {
        current: current.0,
        current_build: current.1,
        feed_channel: &manifest.channel,
        install: &install,
        platform_key,
        feed: &FeedReading::Verified(Box::new(manifest.clone())),
        memory: &DeviceMemory::default(),
        quiet: false,
        now: manifest.issued_at,
        device: Device {
            phase: Phase::Ready,
            ..Device::default()
        },
    });
    let prompt = serde_json::to_value(verdict.prompt).unwrap_or(Value::Null);
    json!({ "prompt": prompt, "level": verdict.level.name(), "code": verdict.reason,
        "target": verdict.target.map(|target| target.to_string()), "release": verdict.release,
        "action": serde_json::to_value(verdict.action).unwrap_or(Value::Null), "stableExit": verdict.stable_exit })
}

fn run(args: &[String]) -> Result<Value, &'static str> {
    let feed = option(args, "--feed").ok_or("usage")?;
    let keys = parse_keys(&option(args, "--keys").ok_or("usage")?);
    let envelope = std::fs::read_to_string(feed).map_err(|_| "feed_unreadable")?;
    let text = open_envelope(&envelope, &keys).map_err(|error| error.code())?;
    let manifest = parse_manifest(&text).map_err(|error| error.code())?;
    let mut out = json!({ "ok": true, "manifest": manifest_json(&manifest) });
    if let Some(current) = option(args, "--current") {
        let current = Version::parse(&current).ok_or("bad_current")?;
        let build = option(args, "--current-build").map_or(Ok(0), |build| build.parse().map_err(|_| "bad_current"))?;
        let key = option(args, "--platform-key").unwrap_or_default();
        out["verdict"] = verdict_json(&manifest, (&current, build), &key, option(args, "--store"));
    }
    Ok(out)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(out) => println!("{out}"),
        Err(code) => {
            println!("{}", json!({ "ok": false, "code": code }));
            std::process::exit(1);
        }
    }
}
