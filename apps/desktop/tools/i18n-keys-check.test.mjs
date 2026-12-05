// Essais du contrôle des clés de texte du bureau (`node --test apps/desktop/tools/i18n-keys-check.test.mjs`).
import assert from "node:assert/strict";
import { test } from "node:test";

import { present, requested } from "./i18n-keys-check.mjs";

const spaces = new Set(["music", "musicOffline", "common"]);

test("une clé d'un espace connu est demandée, avec sa ligne", () => {
  const source = 'let a = 1;\nlet b = t!("music:player.fromDevice");\n';
  assert.deepEqual(requested(source, spaces), [["music:player.fromDevice", 2]]);
});

test("ni commentaire, ni préfixe, ni espace inconnu, ni module d'essais", () => {
  const source = [
    '//! t!("music:doc.example")',
    "    // t!(\"music:comment\")",
    'let prefix = "music:moods.";',
    'let other = "track:abc";',
    'let ok = t!("musicOffline:player.fromDevice");',
    "#[cfg(test)]",
    "mod tests {",
    '    const FAKE: &str = "music:does.not.exist";',
    "}",
  ].join("\n");
  assert.deepEqual(requested(source, spaces), [["musicOffline:player.fromDevice", 5]]);
});

test("le littéral sans espace d'un t! est une clé de common", () => {
  assert.deepEqual(requested('t!("saved")', spaces), [["common:saved", 1]]);
  // Une fonction locale `tr` qui préfixe son espace ne compte pas.
  assert.deepEqual(requested('tr("title")', spaces), []);
});

test("une clé de pluriel est présente par l'une de ses formes", () => {
  const table = new Set(["music:tracks_one", "music:tracks_other", "music:title"]);
  assert.equal(present(table, "music:tracks"), true);
  assert.equal(present(table, "music:title"), true);
  assert.equal(present(table, "music:player.fromDevice"), false);
});
