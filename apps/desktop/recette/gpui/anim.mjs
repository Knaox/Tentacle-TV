#!/usr/bin/env node
// D-1 / D-16 / D-17 : les ANIMATIONS du bureau GPUI image par image contre le film de CEF (`anim/<scène>/<variante>/`).
// Les MÊMES gestes que `ref/motion-catalog.mjs`, puis une rafale de `shot` (le rendu de la fenêtre, ~55 ms l'image ;
// sans la couche vidéo ni le verre natif : on juge les variantes SANS verre). Pour chaque scène :
//   - la COURBE : distance de chaque image à l'image finale, rapportée à celle de la première (1 → 0), pour CEF
//     (`f+NNNN.jpg`) et pour GPUI ; on en tire t50 (à mi-chemin) et t90 (à 90 %) — deux animations qui ont la même
//     durée et la même courbe ont les mêmes t50 / t90 ;
//   - une PLANCHE : CEF en haut, GPUI en bas, aux mêmes instants.
//
//   node apps/desktop/recette/gpui/anim.mjs [--scenes a,b] [--variant sombre-sans-verre] [--head <sha>] [--port 5911]
import { spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { bancSession } from "../ref/host.mjs";
import { resolveIds } from "../ref/ids.mjs";
import { openApp } from "./app.mjs";

const arg = (name, fallback) => {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 ? process.argv[at + 1] : fallback;
};
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
const ANIM = `${process.env.HOME}/.cache/tentacle-coeur/reference/cef-0660079d1/anim`;
const head = arg("head", "?");
const variant = arg("variant", "sombre-sans-verre");
const theme = variant.startsWith("clair") ? "light" : "dark";
const OUT = join(ANIM, `gpui-${head}`, "anim");
const FONT = "/System/Library/Fonts/Supplemental/Arial.ttf";
const ids = await resolveIds(await bancSession("Knaoxtest"));
const charade = ids.charade ?? "9308c1b5ece4cbf0b59e051a6f680d6b";
const inside = (m) => m && m.x >= 0 && m.x + m.width <= 1440 && m.y > 60 && m.y + m.height < 900;

/**
 * Amène au centre de la fenêtre la 2e affiche de la première rangée d'affiches (« Derniers ajouts — Films » : Charade
 * au banc), comme la scène de CEF (`scrollIntoView({ block: "center" })`).
 */
async function centerCharade(app) {
  const posters = async () => ((await app.ask({ op: "find", name: "card." })).marks ?? []).filter((m) => m.height > m.width && !m.name.includes(".mini") && m.x >= 0 && m.x + m.width <= 1440);
  let target = null;
  for (let step = 0; step < 8 && !target; step++) {
    const visible = (await posters()).filter(inside).sort((a, b) => a.y - b.y || a.x - b.x);
    const row = visible.filter((m) => Math.abs(m.y - (visible[0]?.y ?? 0)) < 4);
    // Par sa PLACE (2e de la rangée, un pas de 222 points après la 1re) : le canal ne garde qu'un repère par nom, et la
    // vignette 16:9 de Charade (une autre rangée) écrase celui de son affiche.
    target = row[0] ? { ...row[0], name: "place-2", x: row[0].x + 222 } : null;
    if (!target) { await app.ask({ op: "wheel", x: 720, y: 450, dx: 0, dy: -400 }); await app.ask({ op: "waitCalm", ms: 4000 }); }
  }
  if (!target) return null;
  await app.ask({ op: "wheel", x: 720, y: 450, dx: 0, dy: -Math.round(target.y + target.height / 2 - 450) });
  await app.ask({ op: "waitCalm", ms: 4000 });
  const dy = Math.round(target.y + target.height / 2 - 450);
  return { ...target, y: target.y - dy };
}
const center = (m) => ({ x: Math.round(m.x + m.width / 2), y: Math.round(m.y + m.height / 2) });

// Chaque scène : `route`, `prepare(app)` (rend ce dont le geste a besoin), `gesture(app, ctx)`, `ms`.
const SCENES = {
  "survol-affiche": { ms: 900, prepare: centerCharade, gesture: (app, card) => app.ask({ op: "pointer", ...center(card) }) },
  "survol-affiche-sortie": { ms: 700, prepare: async (app) => { const c = await centerCharade(app); await app.ask({ op: "pointer", ...center(c) }); await wait(1100); return c; }, gesture: (app) => app.ask({ op: "pointer", x: 700, y: 880 }) },
  "rangee-fleche": { ms: 1200, prepare: async (app) => { const c = await centerCharade(app); await app.ask({ op: "pointer", ...center(c) }); await wait(800); return c; },
    // La flèche droite de la rangée : au bord droit, à la hauteur des affiches (pas de repère au canal).
    gesture: (app, card) => app.ask({ op: "click", x: 1399, y: Math.round(card.y + card.height / 2) }) },
  // La scène : la deuxième vignette de sa bande change le décor, le titre et les couleurs.
  "scene-suivante": { ms: 1800, prepare: async (app) => (await app.ask({ op: "find", name: "scene.thumb." })).marks?.sort((a, b) => a.x - b.x)[1],
    gesture: async (app, thumb) => { await app.ask({ op: "pointer", ...center(thumb) }); return app.ask({ op: "click", ...center(thumb) }); } },
  "banniere-repos": { ms: 8000, step: 120, gesture: (app) => app.ask({ op: "pointer", x: 720, y: 160 }) },
  "pour-vous-banniere": { route: "/recommendations", env: ["TENTACLE_REF_RECO_SPOTLIGHT=1"], ms: 8000, step: 120, gesture: (app) => app.ask({ op: "pointer", x: 720, y: 160 }) },
  "menu-compte": { ms: 600, gesture: (app) => app.ask({ op: "click", find: "nav-avatar" }) },
  "menu-compte-fermeture": { ms: 600, prepare: async (app) => { await app.ask({ op: "click", find: "nav-avatar" }); await wait(800); }, gesture: (app) => app.ask({ op: "key", key: "escape" }) },
  "menu-colonne": { ms: 600, gesture: (app) => app.ask({ op: "click", find: "nav-customize" }) },
  notifications: { ms: 600, gesture: (app) => app.ask({ op: "click", find: "nav-bell" }) },
  palette: { ms: 600, gesture: (app) => app.ask({ op: "key", key: "cmd-k" }) },
  "palette-fermeture": { ms: 600, prepare: async (app) => { await app.ask({ op: "key", key: "cmd-k" }); await wait(900); }, gesture: (app) => app.ask({ op: "key", key: "escape" }) },
};

function distance(a, b) {
  const run = spawnSync("magick", ["compare", "-metric", "RMSE", a, "-resize", "240x150!", b, "-resize", "240x150!", "null:"], { encoding: "utf8" });
  return Number(/\(([0-9.e-]+)\)/.exec(`${run.stderr ?? ""}${run.stdout ?? ""}`)?.[1] ?? NaN);
}
/** La courbe normalisée (1 → 0) d'une suite d'images datées, et ses t50 / t90. */
function curve(frames) {
  if (frames.length < 2) return { t50: null, t90: null, n: frames.length };
  const last = frames.at(-1).path;
  const d0 = distance(frames[0].path, last) || 1e-9;
  const rows = frames.map((f) => ({ at: f.at, v: distance(f.path, last) / d0 }));
  const first = (limit) => rows.find((r) => r.v <= limit)?.at ?? null;
  return { t50: first(0.5), t90: first(0.1), d0: Number(d0.toFixed(4)), n: frames.length };
}
const cefFrames = (scene) => {
  const dir = join(ANIM, scene, variant);
  if (!existsSync(dir)) return [];
  return readdirSync(dir).filter((f) => /^f\+\d+\.jpg$/.test(f)).map((f) => ({ at: Number(f.slice(2, 6)), path: join(dir, f) })).sort((a, b) => a.at - b.at);
};

const port = Number(arg("port", "5911"));
const scenes = arg("scenes", Object.keys(SCENES).join(",")).split(",");
mkdirSync(OUT, { recursive: true });
for (const name of scenes) {
  const scene = SCENES[name];
  const dir = join(OUT, name, variant);
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  const env = [`TENTACLE_THEME=${theme}`, "TENTACLE_LANG=fr", ...(variant.endsWith("sans-verre") ? ["TENTACLE_LIQUID_GLASS=off"] : []), ...(scene.env ?? [])];
  // Aperçus COUPÉS : le film de CEF n'ouvre aucune mini-carte dans ces scènes (le survol seul y est jugé ; le départ
  // d'un aperçu se mesure à part, `preview.mjs`).
  const base = JSON.parse(readFileSync(`${process.env.HOME}/.cache/tentacle-coeur/recette/v4/session-Knaoxtest.json`, "utf8"));
  const session = `${process.env.HOME}/.cache/tentacle-coeur/recette/v4/session-anim.json`;
  writeFileSync(session, JSON.stringify({ ...base, storage: { ...(base.storage ?? {}), tentacle_trailer_previews: "0" } }), { mode: 0o600 });
  const app = await openApp({ port, session, env });
  const frames = [];
  try {
    await app.ask({ op: "waitCalm", ms: 12000 });
    if (scene.route) { await app.ask({ op: "go", route: scene.route }); await app.ask({ op: "waitCalm", ms: 9000 }); await wait(1500); }
    const ctx = scene.prepare ? await scene.prepare(app) : null;
    await app.ask({ op: "waitCalm", ms: 3000 });
    const t0 = performance.now();
    await scene.gesture(app, ctx);
    while (performance.now() - t0 < scene.ms) {
      const at = Math.round(performance.now() - t0);
      const path = join(dir, `g+${String(at).padStart(4, "0")}.png`);
      if ((await app.ask({ op: "shot", path })).ok) frames.push({ at, path });
      if (scene.step) await wait(scene.step);
    }
    await wait(400);
    const final = join(dir, "g+final.png");
    await app.ask({ op: "shot", path: final });
    frames.push({ at: scene.ms, path: final });
  } finally {
    await app.close();
  }
  const cef = cefFrames(name);
  const c = curve(cef);
  const g = curve(frames);
  // Planche : 8 instants communs, CEF en haut, GPUI en bas.
  const times = [0, 0.06, 0.12, 0.2, 0.3, 0.45, 0.65, 1].map((f) => Math.round(f * scene.ms));
  const nearest = (list, t) => list.reduce((best, f) => (Math.abs(f.at - t) < Math.abs(best.at - t) ? f : best), list[0]);
  const tiles = [];
  for (const [label, list] of [["CEF", cef], ["GPUI", frames]]) {
    for (const t of times) { const f = list.length ? nearest(list, t) : null; if (f) tiles.push("-label", `${label} ${f.at}`, f.path); }
  }
  if (tiles.length) spawnSync("magick", ["montage", "-font", FONT, ...tiles, "-tile", "8x", "-geometry", "320x200+2+2", "-pointsize", "16", join(dir, "planche.jpg")]);
  const line = `| ${new Date().toISOString().slice(0, 16)} | tête ${head} | ${name} | ${variant} | CEF t50 ${c.t50} · t90 ${c.t90} (${c.n} img) | GPUI t50 ${g.t50} · t90 ${g.t90} (${g.n} img) |`;
  appendFileSync(join(ANIM, "anim-gpui.md"), `${line}\n`);
  console.log(line);
}
process.exit(0);
