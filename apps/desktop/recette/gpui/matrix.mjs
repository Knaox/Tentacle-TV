#!/usr/bin/env node
// Matrice route × thème du bureau GPUI contre la RÉFÉRENCE CEF (session `recette`, vague 4).
// Pour chaque route du catalogue de la référence : `go`, `waitCalm`, `shot` (rendu relu du GPU, sans écran), puis la
// différence pixel à pixel avec `<référence>/<zone>/<route>/<variante>/page.png` et une paire côte à côte.
//
//   export CARGO_TARGET_DIR=~/.cache/tentacle-coeur/target/v4-recette
//   node apps/desktop/recette/gpui/matrix.mjs --lot coquille,accueil,bibliotheque,fiche --out <dossier jetable>
//        [--themes sombre,clair] [--verre] [--only <id,id>] [--port 5790] [--account Knaoxtest] [--states]
//
// `--states` rejoue aussi les états SIMPLES de la référence (survol, clic) AUX MÊMES COORDONNÉES que dans la
// référence (le centre du contrôle relevé) : un bureau identique y répond pareil. Les captures sont jetables.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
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
const out = arg("out", "");
const port = Number(arg("port", "5790"));
const account = arg("account", "Knaoxtest");
const themes = arg("themes", "sombre,clair").split(",");
const glass = process.argv.includes("--verre");
const only = arg("only", "").split(",").filter(Boolean);
if (!out) {
  console.error("matrice : --out <dossier jetable> est requis");
  process.exit(2);
}
const COMPARE = join(here, "../../../../ui/recette/compare.mjs");
const routes = arg("lot", "coquille").split(",").flatMap((name) => LOTS[name] ?? []).filter((r) => (r.account ?? "Knaoxtest") === account && !r.stay && (!only.length || only.includes(r.id)));
const session = await bancSession(account);
const ids = await resolveIds(session);
const sessionFile = `${process.env.HOME}/.cache/tentacle-coeur/recette/v4/session-${account}.json`;
mkdirSync(join(out, "paires"), { recursive: true });

const app = await openApp({ port, session: sessionFile, env: [`TENTACLE_THEME=${themes[0] === "clair" ? "light" : "dark"}`] });
const rows = [];
/** Capture, compare à la référence, pose la paire ; rend la part de pixels différents (ou null). */
async function judge(name, refPng) {
  const shot = join(out, `${name}.png`);
  const taken = await app.ask({ op: "shot", path: shot });
  if (!taken.ok) return { note: `capture refusée : ${taken.error}` };
  if (!existsSync(refPng)) return { note: "référence absente" };
  let share = null;
  let note = "";
  try {
    const text = execFileSync("node", [COMPARE, refPng, shot], { encoding: "utf8" });
    share = Number(/([\d.]+) % de pixels différents/.exec(text)?.[1]);
  } catch (error) {
    note = String(error.stderr || error.message).split("\n")[0].slice(0, 90);
  }
  try {
    execFileSync("magick", [refPng, "-resize", "720x", shot, "-resize", "720x", "+append", join(out, "paires", `${name}.png`)]);
  } catch { /* ImageMagick absent : les deux images restent dans leurs dossiers */ }
  return { share, note };
}
try {
  console.log(`état : ${JSON.stringify(await app.ask({ op: "waitCalm", ms: 12000 }))} ${JSON.stringify((await app.ask({ op: "state" })).window ?? {})}`);
  for (const theme of themes) {
    await app.ask({ op: "theme", mode: theme === "clair" ? "light" : "dark" });
    const variant = `${theme}-${glass ? "verre" : "sans-verre"}`;
    for (const route of routes) {
      const path = typeof route.path === "function" ? route.path(ids) : route.path;
      if (!path) continue;
      const went = await app.ask({ op: "go", route: path });
      const calm = await app.ask({ op: "waitCalm", ms: 10000 });
      const state = await app.ask({ op: "state" });
      const base = await judge(`${route.zone}-${route.id}.${theme}`, join(REF, route.zone, route.id, variant, "page.png"));
      rows.push({ id: `${route.zone}/${route.id}`, theme, path, at: state.route ?? "?", went: went.ok, calm: calm.ok, ...base });
      console.log(`${theme} ${route.zone}/${route.id} → ${state.route ?? "?"} ${went.ok ? "" : "(go refusé : " + went.error + ") "}${calm.ok ? "" : "(pas au calme) "}: ${base.share ?? "—"} % ${base.note ?? ""}`);
      if (!process.argv.includes("--states")) continue;
      // Les états simples : UN geste, joué aux coordonnées du contrôle dans la référence.
      const controls = join(REF, route.zone, route.id, variant, "page.dom.json");
      if (!existsSync(controls)) continue;
      const dump = JSON.parse(readFileSync(controls, "utf8")).controls;
      for (const st of route.states ?? []) {
        const step = st.steps.length === 1 ? st.steps[0] : null;
        const target = step?.hover ?? step?.click;
        const want = target && typeof target === "object" ? target.label ?? target.text : null;
        const hit = want ? [...dump.buttons, ...dump.links].find((c) => c["aria-label"] === want || c.title === want || c.label === want || c.label.startsWith(want)) : null;
        if (!hit) continue;
        const [x, y] = [hit.r[0] + hit.r[2] / 2, hit.r[1] + hit.r[3] / 2];
        await app.ask({ op: step.click ? "click" : "pointer", x, y });
        await new Promise((done) => setTimeout(done, step.wait ?? 800));
        const s = await judge(`${route.zone}-${route.id}.etat-${st.name}.${theme}`, join(REF, route.zone, route.id, variant, `etat-${st.name}.png`));
        rows.push({ id: `${route.zone}/${route.id} · ${st.name}`, theme, path, at: "", went: true, calm: true, ...s });
        console.log(`${theme}   état ${st.name} (${Math.round(x)},${Math.round(y)}) : ${s.share ?? "—"} % ${s.note ?? ""}`);
        await app.ask({ op: "key", key: "escape" });
        await app.ask({ op: "pointer", x: 2, y: 898 });
        await app.ask({ op: "go", route: path });
        await app.ask({ op: "waitCalm", ms: 6000 });
      }
    }
  }
} finally {
  const fronts = await app.close();
  console.log(`premier plan : avant « ${fronts.before} », après « ${fronts.after} » ; journal : ${app.journal}`);
}
const table = ["| Route | Thème | Adresse rendue | Écart (pixels différents) | Note |", "|---|---|---|---|---|",
  ...rows.map((r) => `| ${r.id} | ${r.theme} | \`${r.at}\` | ${r.share === null || r.share === undefined ? "—" : `${r.share} %`} | ${[r.went ? "" : "go refusé", r.calm ? "" : "pas au calme", r.note].filter(Boolean).join(" ; ")} |`)];
writeFileSync(join(out, "matrice.md"), table.join("\n"));
process.exit(0);
