// Le relevé des règles TypeScript d'une app : ce qu'il compte (joué par la CI, sans dépendance).
import assert from "node:assert/strict";
import { test } from "node:test";
import { exportedNames, folderOf, importsOf, rises, rulesIn, unusedExemptions } from "./ts-rules.mjs";

const door = exportedNames('export {\n  useCoreQuery, type CoreQuery,\n} from "../core/data/useCoreQuery";\nexport { askCore } from "../core/askCore";');
const rules = (code, exempt) => rulesIn(importsOf(code), door, exempt);

test("la porte du moteur et les textes ne sont pas des règles", () => {
  assert.deepEqual([...door], ["useCoreQuery", "CoreQuery", "askCore"]);
  assert.deepEqual(rules('import { useCoreQuery } from "@tentacle-tv/api-client";'), {});
  assert.deepEqual(rules('import { i18n } from "@tentacle-tv/shared";\nimport { LICENSES } from "@tentacle-tv/shared/licenses";'), {});
});

test("une règle compte, même à côté de la porte, sur plusieurs lignes, ou importée d'un coup", () => {
  assert.deepEqual(rules('import {\n  useCoreQuery,\n  useLiked as liked,\n} from "@tentacle-tv/api-client";'), { "api-client": ["useLiked"] });
  assert.deepEqual(rules('import { deviceModel, type KeptMusicState } from "@tentacle-tv/offline-core/music";'), { "offline-core": ["deviceModel"] });
  assert.deepEqual(rules('const all = await import("@tentacle-tv/shared/octave");'), { shared: ["*"] });
  assert.deepEqual(rules('export { octavePaths } from "@tentacle-tv/shared/octave/mode";'), { shared: ["octavePaths"] });
});

test("un type et une phrase ne comptent pas", () => {
  assert.deepEqual(rules('import type { MediaItem } from "@tentacle-tv/shared";\nimport { type MusicTrack } from "@tentacle-tv/shared/music";'), {});
  assert.deepEqual(rules('/** Autrefois : import { a } from "@tentacle-tv/shared" */\n// import { b } from "@tentacle-tv/api-client";'), {});
});

test("un dossier qui monte est refusé, même si un autre descend", () => {
  const was = { shared: { "octave/offline": 3, hooks: 1 } };
  assert.deepEqual(rises(was, { shared: { "octave/offline": 2, hooks: 1 } }), []);
  assert.deepEqual(rises(was, { shared: { "octave/offline": 1, hooks: 2 } }), [{ package: "shared", folder: "hooks", was: 1, now: 2 }]);
  assert.deepEqual(rises(was, { "api-client": { neuf: 1 } }), [{ package: "api-client", folder: "neuf", was: 0, now: 1 }]);
  assert.equal(folderOf("octave/offline/rows/Row.tsx"), "octave/offline");
  assert.equal(folderOf("App.tsx"), ".");
});

test("ce qui reste exprès ne compte pas, dans son paquet seulement, et une exemption sans emploi se voit", () => {
  const exempt = [{ why: "un jeton de dessin", package: "shared", names: ["SPACING"] }];
  assert.deepEqual(rules('import { SPACING, resumeOf } from "@tentacle-tv/shared";', exempt), { shared: ["resumeOf"] });
  assert.deepEqual(rules('import { SPACING } from "@tentacle-tv/api-client";', exempt), { "api-client": ["SPACING"] });
  assert.deepEqual(unusedExemptions(new Set(["api-client:SPACING"]), exempt), ["shared:SPACING"]);
  assert.deepEqual(unusedExemptions(new Set(["shared:SPACING"]), exempt), []);
});
