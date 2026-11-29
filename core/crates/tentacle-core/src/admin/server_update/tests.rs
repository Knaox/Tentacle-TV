//! La parité de la carte « Serveur Tentacle » avec le TypeScript (`serverUpdate.parity.test.ts`).

use serde::Deserialize;
use serde_json::{Value, json};

use super::commands::{ServerInstall, build_update_commands};
use super::{ServerUpdateInput, compare_server_versions, parse_server_version, resolve_server_update};
use crate::parity;

#[derive(Deserialize)]
struct Pair {
    a: String,
    b: String,
}

#[test]
fn versions_match_typescript() {
    for case in parity::load::<Pair, Value>("admin/serverVersions.cases.json") {
        let order = compare_server_versions(&case.input.a, &case.input.b) as i8;
        let rendered = json!({ "parsed": parse_server_version(&case.input.a), "order": order });
        parity::assert_same_json(&rendered, &case.expected, &case.name);
    }
}

#[test]
fn verdict_matches_typescript() {
    for case in parity::load::<ServerUpdateInput, Value>("admin/serverUpdate.cases.json") {
        parity::assert_same_json(&resolve_server_update(&case.input), &case.expected, &case.name);
    }
    parity::assert_door_parity("admin", "serverUpdate", "admin/serverUpdate.cases.json", 12);
}

#[derive(Deserialize)]
struct CommandsInput {
    install: ServerInstall,
    latest: Option<String>,
}

#[test]
fn commands_match_typescript() {
    for case in parity::load::<CommandsInput, Value>("admin/updateCommands.cases.json") {
        let rendered = build_update_commands(&case.input.install, case.input.latest.as_deref());
        parity::assert_same_json(&rendered, &case.expected, &case.name);
    }
    parity::assert_door_parity("admin", "updateCommands", "admin/updateCommands.cases.json", 12);
}
