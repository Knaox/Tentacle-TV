// Les essais de la preuve « ce paquet porte le moteur » : des paquets fabriqués, ni NDK ni Xcode demandés.
//   node --test core/tools/engine-check.test.mjs
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { checkPackage } from "./engine-check.mjs";

const script = fileURLToPath(new URL("./engine-check.mjs", import.meta.url));
const root = mkdtempSync(join(tmpdir(), "engine-check-"));
after(() => rmSync(root, { recursive: true, force: true }));

const ON = "\0bruit\0tentacle-engine:jellyfin-direct=on;\0suite";
const OFF = "\0bruit\0tentacle-engine:jellyfin-direct=off;\0suite";
const MACH_O = Buffer.from("cffaedfe", "hex");
const app = (text) => Buffer.concat([MACH_O, Buffer.from(text)]);
const BRIDGE = "…Lcom/tentacletv/core/TentacleCoreBridge;…";

let count = 0;
/** Un paquet zip de ces fichiers. */
function pack(extension, content) {
  const from = join(root, `p${(count += 1)}`);
  for (const [name, text] of Object.entries(content)) {
    mkdirSync(dirname(join(from, name)), { recursive: true });
    writeFileSync(join(from, name), text);
  }
  const out = `${from}.${extension}`;
  execFileSync("zip", ["-q", "-r", out, "."], { cwd: from });
  return out;
}
const problems = (results) => results.filter(({ problem }) => problem).map(({ name, problem }) => `${name} : ${problem}`);

test("un AAB complet passe, avec ou sans exigence sur la connexion directe", () => {
  const aab = pack("aab", { "base/lib/arm64-v8a/libtentacle_core.so": OFF, "base/lib/x86/libtentacle_core.so": OFF, "base/dex/classes2.dex": BRIDGE });
  assert.deepEqual(problems(checkPackage(aab, { abis: ["arm64-v8a", "x86"], direct: false })), []);
  assert.deepEqual(problems(checkPackage(aab, { abis: ["arm64-v8a"] })), []);
});

test("une ABI sans moteur, une connexion directe de travers, une classe renommée par R8 : chacune se nomme", () => {
  const aab = pack("aab", { "base/lib/arm64-v8a/libtentacle_core.so": ON, "base/lib/x86/libautre.so": OFF, "base/dex/classes.dex": "La/b/c;" });
  assert.deepEqual(problems(checkPackage(aab, { abis: ["arm64-v8a", "x86"], direct: false })), [
    "arm64-v8a/libtentacle_core.so : connexion directe allumée, attendue éteinte",
    "x86/libtentacle_core.so : absente",
    "com.tentacletv.core.TentacleCoreBridge : absente (R8 ?)",
  ]);
});

test("un .ipa porte le moteur dans l'exécutable de l'app, pas ailleurs", () => {
  const good = pack("ipa", { "Payload/TentacleTV.app/TentacleTV": app(ON), "Payload/TentacleTV.app/Info.plist": "" });
  assert.deepEqual(problems(checkPackage(good, { direct: true })), []);
  const bad = pack("ipa", { "Payload/TentacleTV.app/TentacleTV": app("rien"), "Payload/TentacleTV.app/notes": ON });
  assert.deepEqual(problems(checkPackage(bad, {})), ["TentacleTV : aucun moteur dedans"]);
});

test("la commande sort en erreur quand il manque quelque chose, ou quand on ne lui dit pas les ABI", () => {
  const run = (...args) => spawnSync(process.execPath, [script, ...args], { encoding: "utf8" });
  const good = pack("ipa", { "Payload/TentacleTV.app/TentacleTV": app(OFF) });
  assert.equal(run(good, "--direct", "false").status, 0);
  assert.equal(run(good, "--direct", "true").status, 1);
  assert.equal(run(pack("aab", { "base/dex/classes.dex": BRIDGE })).status, 1);
  assert.equal(run(join(root, "absent.ipa")).status, 1);
  assert.equal(run(good, "--direct", "peut-être").status, 2);
});
