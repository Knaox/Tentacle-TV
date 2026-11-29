#!/usr/bin/env node
// La CARTE du bureau GPUI contre la référence CEF (session `recette`, vague 4E, D-51) : chaque route du catalogue,
// par thème, AVEC SERVEUR ou EN DIRECT (Jellyfin seul). Pour chaque route : `go`, `waitCalm`, `state`, `shot`
// (rendu relu du GPU), écart pixel à pixel avec `<référence>/<zone>/<route>/<variante>/page.png` et une paire
// côte à côte, plus un résultat JSON (adresse rendue, calme, modale, images encore en vol, écart).
//
//   node apps/desktop/recette/gpui/carte.mjs --lot accueil,bibliotheque --mode serveur|direct --out <dossier jetable>
//        [--themes sombre,clair] [--account Knaoxtest] [--port 5900] [--only id,id] [--variant verre|sans-verre]
//        [--wait 10000] [--settle 600] [--slices]  (tranches défilées de 800 pt, comme la référence)
//
// Le mode direct prend la séance de `direct-session.mjs` ; les identifiants du banc sont lus avec la séance
// SERVEUR gardée (mêmes comptes Jellyfin). Les captures sont jetables (dossier hors dépôt, effacé après usage).
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { LOTS } from "../ref/catalog/index.mjs";
import { bancSession } from "../ref/host.mjs";
import { resolveIds } from "../ref/ids.mjs";
import { openApp } from "./app.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const arg = (name, fallback) => {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 ? process.argv[at + 1] : fallback;
};
const REF = arg("ref", `${process.env.HOME}/.cache/tentacle-coeur/reference/cef-0660079d1`);
const KEEP = `${process.env.HOME}/.cache/tentacle-coeur/recette/v4`;
const out = arg("out", "");
const mode = arg("mode", "serveur");
const port = Number(arg("port", "5900"));
const account = arg("account", "Knaoxtest");
const themes = arg("themes", "sombre,clair").split(",");
const variantKind = arg("variant", "verre");
const only = arg("only", "").split(",").filter(Boolean);
const waitMs = Number(arg("wait", "10000"));
const settle = Number(arg("settle", "600"));
const slices = process.argv.includes("--slices");
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
if (!out) {
  console.error("carte : --out <dossier jetable> est requis");
  process.exit(2);
}
const COMPARE = join(here, "../../../../ui/recette/compare.mjs");
const wanted = (r) => (r.account ?? "Knaoxtest") === account && !r.stay && (!only.length || only.includes(r.id));
const routes = arg("lot", "coquille").split(",").flatMap((name) => LOTS[name] ?? []).filter(wanted);
const ids = await resolveIds(await bancSession(account));
const sessionFile = mode === "direct" ? join(KEEP, `session-direct-${account}.json`) : join(KEEP, `session-${account}.json`);
if (!existsSync(sessionFile)) {
  console.error(`séance absente : ${sessionFile} (direct : node apps/desktop/recette/gpui/direct-session.mjs ${account})`);
  process.exit(2);
}
mkdirSync(join(out, "paires"), { recursive: true });

/** Capture, compare à la référence, pose la paire ; rend la part de pixels différents (ou null). */
async function judge(app, name, refPng) {
  const shot = join(out, `${name}.png`);
  const taken = await app.ask({ op: "shot", path: shot });
  if (!taken.ok) return { note: `capture refusée : ${taken.error}` };
  if (!existsSync(refPng)) return { note: "référence absente", shot };
  let share = null;
  let note = "";
  try {
    const text = execFileSync("node", [COMPARE, refPng, shot], { encoding: "utf8" });
    share = Number(/([\d.]+) % de pixels différents/.exec(text)?.[1]);
  } catch (error) {
    note = String(error.stderr || error.message).split("\n")[0].slice(0, 90);
  }
  const pair = join(out, "paires", `${name}.jpg`);
  try {
    execFileSync("magick", [refPng, "-resize", "720x", shot, "-resize", "720x", "+append", "-quality", "82", pair]);
  } catch { /* ImageMagick absent : les deux images restent dans leurs dossiers */ }
  return { share, note, shot, pair };
}

const rows = [];
const app = await openApp({ port, session: sessionFile, env: [`TENTACLE_THEME=${themes[0] === "clair" ? "light" : "dark"}`, "TENTACLE_LANG=fr"] });
try {
  const boot = await app.ask({ op: "waitCalm", ms: 15000 });
  const first = await app.ask({ op: "state" });
  console.log(`démarrage : calme ${boot.ok} ; route ${first.route} ; fenêtre ${JSON.stringify(first.window ?? {})} ; modale ${first.modal ?? "—"}`);
  // 5900 est le port du partage d'écran de macOS : un canal qui ne répond pas comme le nôtre arrête tout.
  if (!first.ok) throw new Error(`canal de banc muet ou étranger (${first.error ?? "?"}) — journal : ${app.journal}`);
  for (const theme of themes) {
    await app.ask({ op: "theme", mode: theme === "clair" ? "light" : "dark" });
    const variant = `${theme}-${variantKind}`;
    for (const route of routes) {
      const path = typeof route.path === "function" ? route.path(ids) : route.path;
      if (!path) {
        rows.push({ id: `${route.zone}/${route.id}`, theme, mode, path: null, note: "identifiant du banc introuvable" });
        continue;
      }
      await app.ask({ op: "key", key: "escape" });
      const t0 = Date.now();
      const went = await app.ask({ op: "go", route: path });
      const calm = await app.ask({ op: "waitCalm", ms: waitMs });
      const calmMs = Date.now() - t0;
      await sleep(settle);
      const state = await app.ask({ op: "state" });
      const name = `${mode}.${theme}.${route.zone}-${route.id}`;
      const verdict = await judge(app, name, join(REF, route.zone, route.id, variant, "page.png"));
      const row = {
        id: `${route.zone}/${route.id}`, title: route.title, theme, mode, path, at: state.route ?? "?", went: went.ok,
        wentError: went.ok ? null : went.error, calm: calm.ok, calmMs, modal: state.modal ?? null,
        inFlight: state.inFlight ?? null, imagesLoading: state.imagesLoading ?? null, ...verdict,
      };
      rows.push(row);
      console.log(`${mode} ${theme} ${row.id} → ${row.at} ${went.ok ? "" : `(go refusé : ${went.error}) `}${calm.ok ? `calme ${calmMs} ms` : "PAS au calme"}${row.modal ? ` modale ${row.modal}` : ""} : ${verdict.share ?? "—"} % ${verdict.note ?? ""}`);
      // `--slices` : les TRANCHES défilées de la référence (`page.y00800.png`…), molette de 800 pt à chaque fois.
      for (let at = 800; slices && existsSync(join(REF, route.zone, route.id, variant, `page.y${String(at).padStart(5, "0")}.png`)); at += 800) {
        await app.ask({ op: "pointer", x: 720, y: 500 });
        await app.ask({ op: "wheel", x: 720, y: 500, dy: -800 });
        await app.ask({ op: "waitCalm", ms: 4000 });
        await sleep(settle);
        const slice = `y${String(at).padStart(5, "0")}`;
        const cut = await judge(app, `${name}.${slice}`, join(REF, route.zone, route.id, variant, `page.${slice}.png`));
        rows.push({ id: `${route.zone}/${route.id}`, slice, theme, mode, path, ...cut });
        console.log(`   tranche ${slice} : ${cut.share ?? "—"} % ${cut.note ?? ""}`);
      }
      if (!app.alive()) {
        console.log("L'APP EST TOMBÉE");
        rows.push({ id: row.id, theme, mode, note: "app tombée" });
        break;
      }
    }
  }
} finally {
  const fronts = await app.close();
  console.log(`premier plan : avant « ${fronts.before} », après « ${fronts.after} » ; journal : ${app.journal}`);
  writeFileSync(join(out, `carte.${mode}.${account}.json`), JSON.stringify(rows, null, 1));
}
process.exit(0);
