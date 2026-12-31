// La garde des règles TypeScript du mobile (jouée par la CI, sans dépendance). Ce qu'elle compte : ts-rules.test.mjs.
import assert from "node:assert/strict";
import { test } from "node:test";
import { MOBILE } from "./mobile-ts-rules.mjs";
import { complaints, survey, unusedExemptions } from "./ts-rules.mjs";

test("le mobile ne prend plus aucune règle TypeScript, et chaque exemption sert encore", () => {
  const { files, used } = survey(MOBILE);
  assert.deepEqual(files, [], "une règle s'écrit dans le moteur ; ce qui reste exprès se nomme dans `exempt`, avec sa raison");
  assert.deepEqual(unusedExemptions(used, MOBILE.exempt), []);
});

test("le mobile ne prend aucune règle TypeScript de plus", () => {
  assert.deepEqual(complaints(MOBILE), [], "une règle nouvelle s'écrit dans le moteur ; voir core/tools/mobile-ts-rules.mjs");
});
