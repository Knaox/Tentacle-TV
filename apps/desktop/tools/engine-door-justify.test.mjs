// Les essais des INTENTIONS relues dans le moteur et des JUSTIFICATIONS de la liste de la garde.
//   node --test apps/desktop/tools/engine-door-justify.test.mjs
import assert from "node:assert/strict";
import { test } from "node:test";
import { doorIntents, intentEnums, variantsOf } from "./engine-door-intents.mjs";
import { justificationProblems, problemOf, summary } from "./engine-door-justify.mjs";
import { importsUnder, membersOf } from "./engine-door-lib.mjs";

const MESSAGE = `
#[derive(Clone, Serialize, Deserialize, TS)]
#[serde(tag = "domain", rename_all = "camelCase")]
pub enum Intent {
    Library(LibraryIntent),
    /// Deux mots : le domaine s'écrit en camelCase.
    WatchTogether(WatchTogetherIntent),
}
`;
const LIBRARY = `
#[derive(Clone, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum LibraryIntent {
    Home(HomeIntent),
    Cards(Box<cards::door::CardsIntent>),
}
`;
const HOME = `
#[serde(tag = "type")]
pub enum HomeIntent {
    /// Un nom écrit à la main, des champs, un attribut sur un champ.
    #[serde(rename = "homeRows", rename_all = "camelCase")]
    HomeRows {
        #[serde(default)]
        #[ts(optional = nullable, type = "Array<unknown>")]
        rows: Option<Vec<Value>>,
        key: String,
    },
    #[serde(rename = "homeEmpty")]
    HomeEmpty,
}
`;
const CARDS = `
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum CardsIntent {
    HeldRow { items: Vec<String> },
    #[serde(untagged)]
    Screen(ScreenIntent),
}

#[cfg(test)]
mod tests {
    pub enum FauxIntent { Rien }
}
`;
const files = [
  ["door/message.rs", MESSAGE],
  ["library/mod.rs", LIBRARY],
  ["library/home.rs", HOME],
  ["library/cards.rs", CARDS],
  ["admin/screen.rs", '#[serde(rename_all = "camelCase")]\npub enum ScreenIntent {\n    FromAdmin,\n}\n'],
  ["library/screen.rs", '#[serde(rename_all = "camelCase")]\npub enum ScreenIntent {\n    BillboardTimings,\n}\n'],
  ["watch_together/mod.rs", '#[serde(tag = "type", rename_all = "camelCase")]\npub enum WatchTogetherIntent {\n    EngineMount,\n}\n'],
];

test("les intentions de la porte se lisent dans le Rust, sujets et sous-sujets compris", () => {
  assert.deepEqual([...doorIntents(files)].sort(), [
    "library.billboardTimings",
    "library.heldRow",
    "library.homeEmpty",
    "library.homeRows",
    "watchTogether.engineMount",
  ]);
});

test("un enum écrit dans les essais n'est pas une intention", () => {
  assert.deepEqual(intentEnums(CARDS).map((found) => found.name), ["CardsIntent"]);
});

test("une variante garde ses attributs, et sa virgule de champ n'en fait pas deux", () => {
  const found = variantsOf('#[serde(rename = "a,b")] A { x: Map<K, V>, y: u8 }, B(Box<C>), D');
  assert.deepEqual(found.map((variant) => [variant.name, variant.content]), [["A", null], ["B", "Box<C>"], ["D", null]]);
});

const INTENTS = new Set(["playback.describeProblem", "text.whenTexts"]);

test("une justification nomme une intention qui existe, ou donne une vraie raison", () => {
  assert.equal(problemOf({ intent: "text.whenTexts" }, "facade", INTENTS), null);
  assert.equal(problemOf({ intent: ["text.whenTexts", "playback.describeProblem"] }, "direct", INTENTS), null);
  assert.match(problemOf({ intent: "text.disparue" }, "facade", INTENTS), /inconnue du moteur : text\.disparue/);
  assert.match(problemOf({ intent: [] }, "facade", INTENTS), /aucune intention/);
  assert.equal(problemOf({ desktop: "La fenêtre PiP du bureau, à nous." }, "keys", INTENTS), null);
  assert.match(problemOf({ desktop: "bureau" }, "keys", INTENTS), /trop courte/);
});

test("une entrée muette est refusée, et une règle n'est jamais un simple adaptateur", () => {
  for (const mute of [undefined, {}, { intent: "text.whenTexts", desktop: "Deux raisons à la fois." }]) {
    assert.match(problemOf(mute, "direct", INTENTS), /sans justification/);
  }
  assert.match(problemOf({ adapter: "Les octets des images de l'app." }, "facade", INTENTS), /ne justifie pas/);
  assert.equal(problemOf({ adapter: "Les octets des images de l'app." }, "network", INTENTS), null);
});

test("un module pris entier compte ses règles une à une", () => {
  const how = { intent: "text.whenTexts" };
  const allowed = { facade: { "family::parental_model": { members: { add_tag: how, remove_tag: how } } } };
  const members = (...names) => ({ facade: new Map([["family::parental_model", new Set(names)]]) });
  assert.deepEqual(justificationProblems(allowed, members("add_tag", "remove_tag"), INTENTS), []);
  const [added, stale] = justificationProblems(allowed, members("add_tag", "format_hour"), INTENTS);
  assert.match(added, /parental_model › format_hour : NOUVEAU/);
  assert.match(stale, /parental_model › remove_tag : PÉRIMÉ/);
  assert.equal(summary(allowed), "2 règles par une intention, 0 déjà dans une réponse, 0 propres au bureau");
});

test("un module se suit sous le nom que le fichier lui donne", () => {
  const text = [
    "use tentacle_client::{AdminUserSheet, user_family_rights as rules};",
    "use tentacle_client::parental_model;",
    "use tentacle_client::search_text::search_score;",
    "fn f() { rules::is_editable(dto); let keys = rules::CREATION_RIGHT_VALUES; let a: rules::Part = b; }",
  ].join("\n");
  assert.deepEqual(importsUnder(text, "tentacle_client"), [
    { path: "AdminUserSheet", local: "AdminUserSheet" },
    { path: "user_family_rights", local: "rules" },
    { path: "parental_model", local: "parental_model" },
    { path: "search_text::search_score", local: "search_score" },
  ]);
  assert.deepEqual(membersOf(text, "rules"), ["CREATION_RIGHT_VALUES", "is_editable"]);
  // Le même mot dans un autre chemin, ou au bout d'un nom, n'est pas ce module.
  assert.deepEqual(membersOf("crate::rules::autre(); my_rules::rien();", "rules"), []);
});
