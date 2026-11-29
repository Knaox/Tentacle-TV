#!/usr/bin/env node
// D-3 : l'OUVERTURE du lecteur du bureau GPUI face à CEF — la scène `instant-ouverture-lecteur` de la référence :
// fiche d'un film (Metropolis au banc) → clic sur « Lecture » / « Reprendre » → le lecteur. Repères (ms après le clic) :
//   route : `state.route` passe à `/watch/…` (sondage du canal) ;
//   1re image : la route + (`first-frame` − `watch`) de la trace du lecteur (`TENTACLE_VIDEO_TRACE`, horloge de l'app).
// CEF (`anim/mesures.md`, 3 prises) : route 45-51 · écran de chargement 54-370 · lecture (barre partie) 96 / 579 / 1137.
// La 1re image vidéo de CEF n'entre pas dans son film (mpv sous la page) : la « lecture » de CEF est la borne comparable.
//
//   node apps/desktop/recette/gpui/player-open.mjs [--repeat 3] [--mode serveur|direct] [--port 5914]
import { mkdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { bancSession } from "../ref/host.mjs";
import { resolveIds } from "../ref/ids.mjs";
import { captureWindow } from "../lib/agent.mjs";
import { openApp } from "./app.mjs";

const arg = (name, fallback) => {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 ? process.argv[at + 1] : fallback;
};
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
const KEEP = `${process.env.HOME}/.cache/tentacle-coeur/recette/v4`;
const OUT = arg("out", `${process.env.HOME}/.cache/tentacle-coeur/reference/cef-0660079d1/anim/gpui-lecteur`);
const mode = arg("mode", "serveur");
mkdirSync(OUT, { recursive: true });
const ids = await resolveIds(await bancSession("Knaoxtest"));
const trace = join(KEEP, `trace-lecteur-${mode}.jsonl`);
rmSync(trace, { force: true });
const session = join(KEEP, mode === "direct" ? "session-direct-Knaoxtest.json" : "session-Knaoxtest.json");
const app = await openApp({ port: Number(arg("port", "5914")), session, env: ["TENTACLE_THEME=dark", "TENTACLE_LANG=fr", `TENTACLE_VIDEO_TRACE=${trace}`] });
const takes = [];
try {
  await app.ask({ op: "waitCalm", ms: 12000 });
  for (let i = 0; i < Number(arg("repeat", "3")); i++) {
    await app.ask({ op: "go", route: `/media/${ids.film}` });
    await app.ask({ op: "waitCalm", ms: 9000 });
    await wait(1500);
    // Le bouton principal de la fiche (« Lecture » / « Reprendre ») : `detail.play`.
    const play = (await app.ask({ op: "find", name: "detail.play" })).marks?.[0];
    if (!play) { takes.push({ error: "pas de bouton de lecture (detail.play)" }); continue; }
    const before = readLines().length;
    const t0 = performance.now();
    await app.ask({ op: "click", x: play.x + play.width / 2, y: play.y + play.height / 2 });
    let route = null;
    while (performance.now() - t0 < 3000) {
      const s = await app.ask({ op: "state" });
      if (String(s.route).startsWith("/watch/")) { route = Math.round(performance.now() - t0); break; }
    }
    await wait(4000);
    const shot = join(OUT, `ouverture-${mode}-${i}.png`);
    captureWindow(app.pid, shot);
    const rows = readLines().slice(before).filter((r) => r.k === "open");
    const at = (step) => rows.find((r) => r.step === step)?.t;
    const watch = at("watch") ?? at("start");
    const steps = Object.fromEntries(["negotiated", "tracks", "first-frame"].map((s) => [s, at(s) != null && watch != null ? at(s) - watch : null]));
    takes.push({ button: play.name, route, ...steps, firstImage: route != null && steps["first-frame"] != null ? route + steps["first-frame"] : null, shot });
    // Retour par l'accueil : Échap seul laisse le lecteur (ou sa sortie) et la fiche suivante ne se peint pas.
    await app.ask({ op: "key", key: "escape" });
    await wait(1200);
    await app.ask({ op: "go", route: "/" });
    await app.ask({ op: "waitCalm", ms: 9000 });
    await wait(800);
  }
} finally {
  await app.close();
}
function readLines() {
  try { return readFileSync(trace, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l)); } catch { return []; }
}
console.log(JSON.stringify(takes, null, 1));
process.exit(0);
