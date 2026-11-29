#!/usr/bin/env node
// D-5 (et D-13, D-12 en complément) : le DÉPART d'un aperçu de bande-annonce au survol tenu d'une affiche de l'accueil,
// bureau GPUI, aperçus allumés (`tentacle_trailer_previews`), VRAIE extraction (YouTube : peu de prises — il bloque
// après ~150 extractions). Rafale de captures SYSTÈME (`screencapture -l` : la vidéo comprise, qu'un `shot` du canal ne
// voit pas), datées depuis le survol ; puis la planche et les distances image à image dans la zone de la carte.
// Référence CEF (`ref/motion-catalog.mjs` › instant-apercu) : mini-carte 413 ms, vidéo 821 ms (chaud), ~3,0/3,7 s froid.
//
//   node apps/desktop/recette/gpui/preview.mjs [--ms 4500] [--repeat 1] [--mode serveur|direct] [--theme dark]
//   node apps/desktop/recette/gpui/preview.mjs --marks 5 …   → au lieu de la rafale : 5 survols dans la MÊME app (le 1er
//   froid, les suivants chauds, comme les prises 2-3 de CEF), repères du kit sondés au canal : `card.<clé>.mini` (née,
//   puis opaque 140 ms plus tard : le « posée » de CEF est l'opacité > 0,95) et `card.<clé>.mini.video` (1re image
//   vidéo peinte). Trace `[aperçu]` du kit dans le journal (`TENTACLE_PREVIEW_TRACE=1`).
import { execFileSync, spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { openApp } from "./app.mjs";

const arg = (name, fallback) => {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 ? process.argv[at + 1] : fallback;
};
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
const KEEP = `${process.env.HOME}/.cache/tentacle-coeur/recette/v4`;
const OUT = arg("out", `${process.env.HOME}/.cache/tentacle-coeur/reference/cef-0660079d1/anim/gpui-apercu`);
const ms = Number(arg("ms", "4500"));
const mode = arg("mode", "serveur");
const theme = arg("theme", "dark");
mkdirSync(OUT, { recursive: true });
const windowIdTool = `${process.env.HOME}/.cache/tentacle-coeur/perf/bin/window-id`;

// La séance + la clé d'appareil qui allume les aperçus (comme la scène de CEF).
const base = JSON.parse(readFileSync(join(KEEP, mode === "direct" ? "session-direct-Knaoxtest.json" : "session-Knaoxtest.json"), "utf8"));
const sessionFile = join(KEEP, `session-apercu-${mode}.json`);
writeFileSync(sessionFile, JSON.stringify({ ...base, storage: { ...(base.storage ?? {}), tentacle_trailer_previews: "1" } }), { mode: 0o600 });

const inside = (m) => m && m.x >= 0 && m.x + m.width <= 1440 && m.y > 60 && m.y + m.height < 900;
async function poster(app) {
  for (let step = 0; step < 8; step++) {
    const all = (await app.ask({ op: "find", name: "card." })).marks ?? [];
    const hit = all.filter((m) => m.height > m.width && inside(m)).sort((a, b) => a.y - b.y || a.x - b.x)[1];
    if (hit) return hit;
    await app.ask({ op: "wheel", x: 720, y: 450, dx: 0, dy: -400 });
    await app.ask({ op: "waitCalm", ms: 5000 });
  }
  return null;
}

if (arg("marks", null)) {
  const app = await openApp({ port: Number(arg("port", "5913")), session: sessionFile, env: [`TENTACLE_THEME=${theme}`, "TENTACLE_LANG=fr", "TENTACLE_PREVIEW_TRACE=1"] });
  const takes = [];
  try {
    await app.ask({ op: "waitCalm", ms: 12000 });
    // Les repères du canal ne s'oublient pas quand la mini-carte se ferme : chaque prise survole une AUTRE affiche
    // (clé neuve). Les titres à l'écran sont préparés d'avance par le serveur (`trailers.previewWarm`) : ce sont les
    // prises « chaudes » de CEF, sauf la toute première (lecteur froid).
    await poster(app); // descend jusqu'à une rangée d'affiches entières
    const all = (await app.ask({ op: "find", name: "card." })).marks ?? [];
    const posters = all.filter((m) => m.height > m.width && inside(m) && !m.name.includes(".mini")).sort((a, b) => a.y - b.y || a.x - b.x);
    if (!posters.length) throw new Error("aucune affiche entière à l'écran");
    for (let i = 0; i < Math.min(Number(arg("marks")), posters.length); i++) {
      const card = posters[i];
      await app.ask({ op: "pointer", x: 700, y: 880 });
      await wait(2500);
      const t0 = performance.now();
      await app.ask({ op: "pointer", x: Math.round(card.x + card.width / 2), y: Math.round(card.y + card.height / 2) });
      const take = { card: card.name };
      while (performance.now() - t0 < ms && !("video" in take)) {
        const names = ((await app.ask({ op: "find", name: "card." })).marks ?? []).map((m) => m.name);
        const at = Math.round(performance.now() - t0);
        if (!("mini" in take) && names.includes(`${card.name}.mini`)) take.mini = at;
        if (names.includes(`${card.name}.mini.video`)) take.video = at;
      }
      takes.push(take);
    }
  } finally {
    await app.close();
  }
  const journal = (() => { try { return readFileSync(app.journal, "utf8"); } catch { return ""; } })();
  writeFileSync(join(OUT, `marques-${mode}-${theme}.log`), journal.split("\n").filter((l) => l.includes("[aperçu]")).join("\n"));
  console.log(JSON.stringify(takes));
  process.exit(0);
}

for (let take = 0; take < Number(arg("repeat", "1")); take++) {
  const dir = join(OUT, `${mode}-${theme}-${take}`);
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  const app = await openApp({ port: Number(arg("port", "5913")), session: sessionFile, env: [`TENTACLE_THEME=${theme}`, "TENTACLE_LANG=fr"] });
  try {
    await app.ask({ op: "waitCalm", ms: 12000 });
    const card = await poster(app);
    if (!card) { console.log("aucune affiche entière à l'écran"); continue; }
    const id = execFileSync(windowIdTool, [String(app.pid)], { encoding: "utf8" }).split(" ")[0];
    const t0 = performance.now();
    await app.ask({ op: "pointer", x: Math.round(card.x + card.width / 2), y: Math.round(card.y + card.height / 2) });
    const frames = [];
    while (performance.now() - t0 < ms) {
      const at = Math.round(performance.now() - t0);
      const file = join(dir, `f${String(at).padStart(5, "0")}.jpg`);
      spawnSync("screencapture", ["-l", id, "-o", "-x", "-t", "jpg", file]);
      frames.push({ at, file });
    }
    // Distances image à image dans la zone de la carte (×2 : écran Retina), élargie pour la mini-carte.
    const crop = `${Math.round((card.width + 400) * 2)}x${Math.round((card.height + 300) * 2)}+${Math.max(0, Math.round((card.x - 200) * 2))}+${Math.max(0, Math.round((card.y - 150) * 2))}`;
    const dist = (a, b) => {
      const r = spawnSync("magick", ["compare", "-metric", "RMSE", a, "-crop", crop, "+repage", "-resize", "240x", b, "-crop", crop, "+repage", "-resize", "240x", "null:"], { encoding: "utf8" });
      return Number(/\(([0-9.e-]+)\)/.exec(`${r.stderr}${r.stdout}`)?.[1] ?? NaN);
    };
    const rows = frames.map((f, i) => ({ at: f.at, d0: dist(f.file, frames[0].file), prev: i ? dist(f.file, frames[i - 1].file) : 0 }));
    writeFileSync(join(dir, "trace.json"), JSON.stringify({ card, crop, rows }, null, 1));
    console.log(`prise ${take} (${mode}, ${theme}) : ${frames.length} images ; d0/Δ :`, rows.map((r) => `${r.at}:${r.d0.toFixed(2)}/${r.prev.toFixed(2)}`).join(" "));
  } finally {
    await app.close();
  }
}
process.exit(0);
