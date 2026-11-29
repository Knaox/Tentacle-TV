#!/usr/bin/env node
// La commande d'essai de Damien, éprouvée en arrière-plan (voir `essai.sh`) depuis un profil VIDE :
// écran de connexion vide, adresse injoignable, mauvais mot de passe, connexion au serveur de banc, séance
// GARDÉE au lancement suivant, `--fresh` qui la retire, connexion directe à Jellyfin, séance gardée en direct.
// Le mot de passe du banc n'est jamais imprimé ; le profil est jetable (jamais celui de Damien).
//
//   node apps/desktop/recette/gpui/essai.mjs --out <dossier jetable> [--port 5791]
import { execFileSync } from "node:child_process";
import { createConnection } from "node:net";
import { mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { frontName, frontPid } from "../lib/agent.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const arg = (name, fallback) => {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 ? process.argv[at + 1] : fallback;
};
const out = arg("out", "");
const port = Number(arg("port", "5791"));
mkdirSync(out, { recursive: true });
const profile = mkdtempSync(join(tmpdir(), "tentacle-essai-profil-"));
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
const [username, password] = execFileSync("bash", ["-c", `. "${process.env.HOME}/.cache/tentacle-test/refonte/banc/env.sh" Knaoxtest >/dev/null 2>&1; printf '%s\\n%s' "$BANC_JF_USER" "$BANC_JF_PASSWORD"`], { encoding: "utf8" }).split("\n");

async function launch(...args) {
  const text = execFileSync("sh", [join(here, "essai.sh"), String(port), profile, ...args], { encoding: "utf8" });
  const pid = Number(/pid=(\d+)/.exec(text)?.[1]);
  const journal = /journal=(\S+)/.exec(text)?.[1];
  let socket = null;
  for (let i = 0; i < 75 && !socket; i++) {
    await wait(200);
    if (frontPid() === pid) { process.kill(pid, "SIGKILL"); throw new Error("ARRÊT : l'app est passée devant"); }
    socket = await new Promise((resolve) => { const s = createConnection({ host: "127.0.0.1", port }); s.once("connect", () => resolve(s)); s.once("error", () => resolve(null)); });
  }
  if (!socket) throw new Error(`canal muet (journal : ${journal})`);
  socket.setEncoding("utf8");
  let buffer = "";
  const waiting = [];
  socket.on("data", (chunk) => { buffer += chunk; for (let at = buffer.indexOf("\n"); at >= 0; at = buffer.indexOf("\n")) { waiting.shift()?.(buffer.slice(0, at)); buffer = buffer.slice(at + 1); } });
  const ask = (request) => new Promise((resolve) => { waiting.push((line) => resolve(JSON.parse(line))); socket.write(`${JSON.stringify(request)}\n`); });
  const route = async () => { await ask({ op: "waitCalm", ms: 9000 }); return (await ask({ op: "state" })).route; };
  const marks = async () => ((await ask({ op: "find", name: "auth." })).marks ?? []).map((m) => m.name);
  const fill = async (field, text) => { await ask({ op: "click", find: field }); await ask({ op: "key", key: "cmd-a" }); await ask({ op: "type", text }); };
  const quit = async () => { await Promise.race([ask({ op: "quit" }), wait(1500)]); socket.destroy(); await wait(700); try { process.kill(pid, "SIGKILL"); } catch { /* parti */ } };
  return { ask, route, marks, fill, quit, journal, pid };
}
const front = frontName();
const say = (label, value) => console.log(`${label} : ${value}`);
try {
  // 1. Profil VIDE.
  let app = await launch();
  say("1. profil vide → route", await app.route());
  say("   repères de l'écran", (await app.marks()).join(" "));
  await app.ask({ op: "shot", path: join(out, "1-vide.png") });
  // 2. Adresse injoignable.
  await app.fill("auth.field.server-url", "http://127.0.0.1:9");
  await app.ask({ op: "key", key: "enter" });
  await wait(4500);
  say("2. adresse injoignable → route", await app.route());
  await app.ask({ op: "shot", path: join(out, "2-injoignable.png") });
  // 3. Serveur de banc, mauvais mot de passe puis le bon.
  await app.fill("auth.field.server-url", "http://127.0.0.1:13001");
  await app.ask({ op: "key", key: "enter" });
  await wait(2500);
  say("3. serveur de banc → repères", (await app.marks()).join(" "));
  await app.fill("auth.field.username", username);
  await app.fill("auth.field.password", "mauvais-mot-de-passe");
  await app.ask({ op: "key", key: "enter" });
  await wait(3500);
  say("   mauvais mot de passe → route", await app.route());
  await app.ask({ op: "shot", path: join(out, "3-mauvais-mot-de-passe.png") });
  await app.fill("auth.field.password", password);
  await app.ask({ op: "key", key: "enter" });
  await wait(4500);
  say("   bon mot de passe → route", await app.route());
  await app.quit();
  // 4. Lancement suivant : la séance est gardée.
  app = await launch();
  say("4. relancé sans --fresh → route", await app.route());
  await app.ask({ op: "shot", path: join(out, "4-relance.png") });
  await app.quit();
  // 5. --fresh : plus de séance ; puis Jellyfin en direct par mot de passe.
  app = await launch("--fresh");
  say("5. relancé avec --fresh → route", await app.route());
  await app.ask({ op: "shot", path: join(out, "5-fresh.png") });
  await app.fill("auth.field.server-url", "http://127.0.0.1:5449");
  await app.ask({ op: "key", key: "enter" });
  await wait(3000);
  await app.ask({ op: "click", find: "auth.use-password" });
  await wait(1000);
  await app.fill("auth.field.username", username);
  await app.fill("auth.field.password", password);
  await app.ask({ op: "key", key: "enter" });
  await wait(4500);
  say("   direct, mot de passe → route", await app.route());
  await app.quit();
  app = await launch();
  say("6. relancé (direct) → route", await app.route());
  const journal = readFileSync(app.journal, "utf8");
  say("   journal du dernier lancement", `${journal.split("\n").length} lignes ; dit son chemin : ${/journal|log/i.test(journal) ? "oui" : "non"} ; erreurs : ${(journal.match(/panic|ERROR/g) ?? []).length} ; adresse du banc écrite : ${/127\.0\.0\.1:(13001|5449)/.test(journal) ? "OUI" : "non"}`);
  await app.quit();
} finally {
  rmSync(profile, { recursive: true, force: true });
  console.log(`premier plan : avant « ${front} », après « ${frontName()} »`);
}
process.exit(0);
