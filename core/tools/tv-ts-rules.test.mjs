// La garde des règles TypeScript de la TV (jouée par la CI, sans dépendance). Ce qu'elle compte : ts-rules.test.mjs.
import assert from "node:assert/strict";
import { test } from "node:test";
import { complaints, survey, unusedExemptions } from "./ts-rules.mjs";
import { TV } from "./tv-ts-rules.mjs";

test("la TV ne prend aucune règle TypeScript de plus : ses plafonds ne font que descendre", () => {
  assert.deepEqual(complaints(TV), [], "une règle nouvelle s'écrit dans le moteur ; voir core/tools/tv-ts-rules.mjs");
});

test("chaque exemption de la TV sert encore, et a sa raison", () => {
  assert.deepEqual(unusedExemptions(survey(TV).used, TV.exempt), []);
  for (const { why, names } of TV.exempt) assert.ok(why.length > 20 && names.length > 0);
});

test("la TV ne garde aucun film sur l'appareil : `offline-core` n'y entre pas", () => {
  assert.deepEqual(survey(TV).counts["offline-core"], {});
});
