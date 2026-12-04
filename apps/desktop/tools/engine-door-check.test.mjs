// Les essais des relevés de la garde « le moteur ne se joint que par la porte ».
//   node --test apps/desktop/tools/engine-door-check.test.mjs
import assert from "node:assert/strict";
import { test } from "node:test";
import {
  TEST_FILE,
  compare,
  directRules,
  facadeRules,
  flattenUse,
  kindOf,
  networkUses,
  pathsUnder,
  productionText,
  storageKeys,
  stripComments,
} from "./engine-door-lib.mjs";

const paths = (uses) => uses.map((use) => use.path);

test("un nom se classe à son écriture", () => {
  assert.equal(kindOf("library::health::outage::OutageView"), "type");
  assert.equal(kindOf("door::Answer::Offline"), "type");
  assert.equal(kindOf("text::clock::media_clock"), "règle");
  assert.equal(kindOf("offline::engine::profile_merge"), "règle");
  assert.equal(kindOf("octave::pages::crossfade::CROSSFADE_MAX_S"), "constante");
  assert.equal(kindOf("playback::overlay::flash::self"), "module");
  assert.equal(kindOf("family::*"), "module");
});

test("une liste d'import se met à plat, alias et imbrications compris", () => {
  assert.deepEqual(flattenUse("a::b", "C, d as e, self as rule, f::{G, h}"), [
    "a::b::C",
    "a::b::d",
    "a::b::self",
    "a::b::f::G",
    "a::b::f::h",
  ]);
});

test("un import sur plusieurs lignes garde la ligne de son `use`", () => {
  const text = ["fn main() {}", "use tentacle_core::playback::recovery::{", "    OutageNoticeModel,", "    outage_notice_of,", "};"].join("\n");
  assert.deepEqual(pathsUnder(text, "tentacle_core"), [
    { path: "playback::recovery::OutageNoticeModel", line: 2 },
    { path: "playback::recovery::outage_notice_of", line: 2 },
  ]);
});

test("seules les règles comptent comme accès direct : un type passe", () => {
  const text = [
    "use tentacle_core::door::{Event, Intent};",
    "use tentacle_core::playback::overlay::flash::{self as rule, FlashInput};",
    "fn f() { let name = tentacle_core::playback::problems::wire_name(kind); }",
    "fn g(a: tentacle_core::door::Answer) { if let tentacle_core::door::Answer::Offline(_) = a {} }",
  ].join("\n");
  assert.deepEqual(paths(directRules(text)), ["playback::overlay::flash::self", "playback::problems::wire_name"]);
});

test("un commentaire ne compte pas, une adresse dans une chaîne ne coupe pas la ligne", () => {
  assert.deepEqual(directRules("//! La règle du moteur (`tentacle_core::text::when`) dit l'heure."), []);
  const kept = stripComments('let url = "https://exemple.test"; use tentacle_core::text::when::format_when; // fin');
  assert.match(kept, /format_when;/);
  assert.doesNotMatch(kept, /fin/);
});

test("les essais sont hors du relevé : le module du pied clôt, un élément seul est sauté", () => {
  const tail = ["use tentacle_core::text::clock::media_clock;", "#[cfg(test)]", "mod tests {", "    use tentacle_core::offline::engine::db::open;", "}"].join("\n");
  assert.deepEqual(paths(directRules(tail)), ["text::clock::media_clock"]);
  const head = ["#[cfg(test)]", "mod tests;", "use tentacle_core::text::clock::media_clock;"].join("\n");
  assert.deepEqual(directRules(head), [{ path: "text::clock::media_clock", line: 3 }]);
  assert.equal(productionText(head).split("\n").length, 3);
});

test("la façade : une fonction ou une constante réexportée se voit, un type non", () => {
  const text = [
    "pub use tentacle_core::text::clock::{UNKNOWN_CLOCK, media_clock, media_clock_ms};",
    "pub use tentacle_core::watch_together::model::{WtInvite, WtMember};",
    "pub use tentacle_core::extensions::names;",
    "pub use tentacle_core::library::search::{self as search_text, SearchRow};",
    "pub use accounts::*;",
  ].join("\n");
  assert.deepEqual(paths(facadeRules(text)), [
    "text::clock::UNKNOWN_CLOCK",
    "text::clock::media_clock",
    "text::clock::media_clock_ms",
    "extensions::names",
    "library::search::self",
  ]);
});

test("les clés de stockage écrites en toutes lettres", () => {
  const text = ['const KEY: &str = "tentacle_pip_video_width";', 'store.get("tentacle_user");', '// "tentacle_ancienne"', 't("settings.title")'].join("\n");
  assert.deepEqual(storageKeys(text), [
    { key: "tentacle_pip_video_width", line: 1 },
    { key: "tentacle_user", line: 2 },
  ]);
});

test("le réseau ouvert hors du moteur", () => {
  assert.deepEqual(networkUses("let client = reqwest::Client::new();\nuse std::net::TcpStream;"), ["reqwest", "std::net"]);
  assert.deepEqual(networkUses("// reqwest n'est pas employé ici\nfn f() {}"), []);
});

test("nouveau et périmé", () => {
  assert.deepEqual(compare(["a", "b", "c"], ["b", "c", "d"]), { added: ["a"], stale: ["d"] });
  assert.deepEqual(compare(["a"], ["a"]), { added: [], stale: [] });
});

test("les fichiers d'essais se reconnaissent à leur nom", () => {
  for (const file of ["tentacle-gpui-offline/src/driver/tests.rs", "tentacle-gpui-shell/src/profile_import/tests.rs", "x/src/registry_state_tests.rs", "x/src/testing/kit.rs"]) {
    assert.ok(TEST_FILE.test(file), file);
  }
  for (const file of ["tentacle-gpui-shell/src/update/trial.rs", "tentacle-gpui-player/src/stage/outage.rs", "x/src/latest.rs"]) {
    assert.ok(!TEST_FILE.test(file), file);
  }
});
