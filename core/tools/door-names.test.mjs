// La garde des noms de la porte refuse bien ce qu'elle doit refuser.
//   node --test core/tools/door-names.test.mjs
import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { doorNameProblems } from "./door-names.mjs";

function check(intent, answer) {
  const directory = mkdtempSync(join(tmpdir(), "door-names-"));
  try {
    const write = (name, body) => writeFileSync(join(directory, `${name}.ts`), `export type ${name} = ${body};\n`);
    write("Intent", '{ "domain": "library" } & LibraryIntent');
    write("Answer", '{ "domain": "library" } & LibraryAnswer');
    write("LibraryIntent", "HomeIntent");
    write("LibraryAnswer", "HomeAnswer");
    write("HomeIntent", intent);
    write("HomeAnswer", answer);
    return doorNameProblems(directory);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

test("une réponse du même type, avec ou sans charge, passe", () => {
  const found = check('{ "type": "home", id: string, } | { "type": "forget" }', '{ "type": "home", "data": { a: string | null } } | { "type": "forget" }');
  assert.deepEqual(found, { intents: 2, problems: [] });
});

test("un nom qui diffère, même d'une majuscule, est refusé des deux côtés", () => {
  const { problems } = check('{ "type": "searchPage" }', '{ "type": "SearchPage", "data": string }');
  assert.equal(problems.length, 2);
});

test("deux gestes rangés sous une seule réponse : le second est refusé", () => {
  const { problems } = check('{ "type": "home" } | { "type": "homeSet" }', '{ "type": "home", "data": string }');
  assert.deepEqual(problems, ["library.homeSet : aucune réponse du même `type`"]);
});

test("une charge hors de `data` est refusée", () => {
  for (const answer of ['{ "type": "home", rows: Array<string>, }', '{ "type": "home" } & Rows']) {
    assert.equal(check('{ "type": "home" }', answer).problems.length, 1, answer);
  }
});
