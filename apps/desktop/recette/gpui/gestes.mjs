#!/usr/bin/env node
// Les GESTES de la carte (D-51) : un état de la référence CEF (`etat-<nom>.png`) rejoué sur le bureau GPUI par le canal
// de banc (repères `find`, clics, touches), capturé, mis en paire avec l'état de CEF. Session `recette`, vague 4E.
//
//   node apps/desktop/recette/gpui/gestes.mjs --lot barre|fiche|… --mode serveur|direct --out <dossier jetable>
//        [--theme sombre|clair] [--account Knaoxtest] [--port 5901]
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { bancSession } from "../ref/host.mjs";
import { resolveIds } from "../ref/ids.mjs";
import { openApp } from "./app.mjs";
import { GESTURES } from "./gestes-lots.mjs";

const arg = (name, fallback) => {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 ? process.argv[at + 1] : fallback;
};
const REF = `${process.env.HOME}/.cache/tentacle-coeur/reference/cef-0660079d1`;
const KEEP = `${process.env.HOME}/.cache/tentacle-coeur/recette/v4`;
const out = arg("out", "");
const mode = arg("mode", "serveur");
const theme = arg("theme", "sombre");
const account = arg("account", "Knaoxtest");
const port = Number(arg("port", "5901"));
const lots = arg("lot", "barre").split(",");
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
if (!out) {
  console.error("gestes : --out <dossier jetable> est requis");
  process.exit(2);
}
mkdirSync(join(out, "paires"), { recursive: true });
const ids = await resolveIds(await bancSession(account));
const session = join(KEEP, mode === "direct" ? `session-direct-${account}.json` : `session-${account}.json`);
const app = await openApp({ port, session, env: [`TENTACLE_THEME=${theme === "clair" ? "light" : "dark"}`, "TENTACLE_LANG=fr"] });

/** Joue une étape : `{ find }` (clic sur un repère), `{ hover }`, `{ key }`, `{ type }`, `{ wait }`, `{ x, y }`. */
async function step(s) {
  if (s.wait) return sleep(s.wait);
  if (s.key) return app.ask({ op: "key", key: s.key });
  if (s.type) return app.ask({ op: "type", text: s.type });
  if (s.wheel) return app.ask({ op: "wheel", x: s.x ?? 720, y: s.y ?? 500, dy: s.wheel });
  const target = s.find ?? s.hover;
  const where = target ? { find: target } : { x: s.x, y: s.y };
  const op = "hover" in s ? "pointer" : "click";
  if (op === "click") await app.ask({ op: "pointer", ...where });
  return app.ask({ op, ...where, ...(s.right ? { button: "right" } : {}) });
}

const rows = [];
try {
  await app.ask({ op: "waitCalm", ms: 15000 });
  for (const gesture of lots.flatMap((name) => GESTURES[name] ?? [])) {
    if (gesture.modes && !gesture.modes.includes(mode)) continue;
    await app.ask({ op: "key", key: "escape" });
    await app.ask({ op: "pointer", x: 700, y: 880 });
    const path = typeof gesture.go === "function" ? gesture.go(ids) : gesture.go;
    await app.ask({ op: "go", route: path });
    await app.ask({ op: "waitCalm", ms: 10000 });
    await sleep(500);
    const answers = [];
    for (const s of gesture.steps) answers.push(await step(s));
    await sleep(gesture.settle ?? 700);
    const state = await app.ask({ op: "state" });
    const name = `${mode}.${theme}.${gesture.ref.replace("/", "-")}.${gesture.state}`;
    const shot = join(out, `${name}.png`);
    const taken = await app.ask({ op: "shot", path: shot });
    const refPng = join(REF, gesture.ref, `${theme}-sans-verre`, `etat-${gesture.state}.png`);
    const pair = join(out, "paires", `${name}.jpg`);
    if (taken.ok && existsSync(refPng)) {
      execFileSync("magick", [refPng, "-resize", "720x", shot, "-resize", "720x", "+append", "-quality", "82", pair]);
    } else if (taken.ok) {
      execFileSync("magick", [shot, "-resize", "720x", "-quality", "82", pair]);
    }
    const refused = answers.filter((a) => a && a.ok === false).map((a) => a.error);
    rows.push({ ...gesture, go: path, steps: undefined, route: state.route, navMenu: state.navMenu, modal: state.modal, refused, pair });
    console.log(`${name} → ${state.route} menu=${state.navMenu ?? "—"} modale=${state.modal ?? "—"}${refused.length ? ` REFUS ${refused.join(",")}` : ""}${existsSync(refPng) ? "" : " (pas d'état CEF)"}`);
  }
} finally {
  const fronts = await app.close();
  console.log(`premier plan : avant « ${fronts.before} », après « ${fronts.after} »`);
  writeFileSync(join(out, `gestes.${mode}.${theme}.json`), JSON.stringify(rows, null, 1));
}
process.exit(0);
