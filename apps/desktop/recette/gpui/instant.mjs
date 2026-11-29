#!/usr/bin/env node
// L'INSTANTANÉ du bureau GPUI face à CEF (session `recette`, vague 4 suite) : les MÊMES gestes que les scènes
// `instant-*` de `ref/motion-catalog.mjs`, les MÊMES repères (ms après le geste) :
//   route : `state.route` a changé ; calme-images : plus d'image en cours ni de demande au moteur (`imagesLoading`,
//   `inFlight` à 0) ; fin-transition : `transition` retombée ; et, si le canal a l'op `trace` (demandée à `socle`),
//   ses horodatages de première image — sinon ces repères sont ceux du SONDAGE (un `state` toutes les ~2 ms), dits tels.
//
//   node apps/desktop/recette/gpui/instant.mjs [--port 5910] [--repeat 5] [--account Knaoxtest] [--server http://127.0.0.1:13001]
//
// Le binaire : `TENTACLE_GPUI_BIN` (construit avec `--features bench`). Arrière-plan, paquet agent, muet (app.mjs).
import { appendFileSync, mkdirSync, rmSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { bancSession } from "../ref/host.mjs";
import { resolveIds } from "../ref/ids.mjs";
import { openApp } from "./app.mjs";

const arg = (name, fallback) => {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 ? process.argv[at + 1] : fallback;
};
const OUT = `${process.env.HOME}/.cache/tentacle-coeur/reference/cef-0660079d1/anim`;
const repeat = Number(arg("repeat", "5"));
const account = arg("account", "Knaoxtest");
const head = arg("head", "?");
// Scènes jouées : `bibliotheque`, `fiche` (Knaoxtest), `profil` (Knaoxadmin : « Qui regarde ? » au démarrage).
const scenes = new Set(arg("scenes", "bibliotheque,fiche,profil").split(","));
const theme = arg("theme", "dark");
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
const session = await bancSession(account);
const ids = await resolveIds(session);
const sessionFile = join(`${process.env.HOME}/.cache/tentacle-coeur/recette/v4`, `session-${account}.json`);

const SHOTS = join(`${process.env.HOME}/.cache/tentacle-coeur/recette/v4`, "gpui-rafale");
/** Distance RMSE de deux captures réduites à 240 px (la règle des repères VU de la référence). */
function distance(a, b) {
  // `magick compare` écrit la mesure sur stderr, en code 0 (identiques) comme en code 1 (différentes).
  const run = spawnSync("magick", ["compare", "-metric", "RMSE", a, "-resize", "240x", b, "-resize", "240x", "null:"], { encoding: "utf8" });
  return Number(/\(([0-9.e-]+)\)/.exec(`${run.stderr ?? ""}${run.stdout ?? ""}`)?.[1] ?? NaN);
}

/**
 * Les repères VU côté GPUI : une RAFALE de `shot` (~60 ms l'un : la granularité) dès le geste, puis l'image finale au
 * calme ; `vu-debut`, `vu-arrivee` (< 0,10), `vu-calme` (< 0,01) comme `ref/motion.mjs`. Une capture est datée à sa
 * demande (ce que la prochaine image présentée montrerait).
 */
async function visual(app, t0, ms, label) {
  rmSync(SHOTS, { recursive: true, force: true });
  mkdirSync(SHOTS, { recursive: true });
  const shots = [];
  while (performance.now() - t0 < ms) {
    const at = Math.round(performance.now() - t0);
    const path = join(SHOTS, `s${String(shots.length).padStart(3, "0")}.png`);
    if ((await app.ask({ op: "shot", path })).ok) shots.push({ at, path });
  }
  await app.ask({ op: "waitCalm", ms: 6000 });
  const last = join(SHOTS, "final.png");
  await app.ask({ op: "shot", path: last });
  // `--keep` : la rafale de chaque prise est gardée (planche à juger contre CEF), sous `anim/gpui-<tête>/rafales/`.
  if (arg("keep", null) && label) {
    const dir = join(OUT, `gpui-${head}`, "rafales", label);
    rmSync(dir, { recursive: true, force: true });
    mkdirSync(dir, { recursive: true });
    for (const s of [...shots, { at: "final", path: last }]) spawnSync("cp", [s.path, join(dir, `${String(s.at).padStart(5, "0")}.png`)]);
  }
  const marks = {};
  const d0 = shots.length ? distance(shots[0].path, last) : NaN;
  for (const s of shots) {
    const d = distance(s.path, last);
    if (!("vu-debut" in marks) && d < d0 * 0.9) marks["vu-debut"] = s.at;
    if (!("vu-arrivee" in marks) && d < 0.1) marks["vu-arrivee"] = s.at;
    if (d < 0.01) { marks["vu-calme"] = s.at; break; }
  }
  return marks;
}

const inside = (m) => m && m.x >= 0 && m.x + m.width <= 1440 && m.y > 60 && m.y + m.height < 900;

/**
 * Amène la carte `card.<id>` au centre de la fenêtre (molette) et la rend si elle y est ENTIÈRE ; sinon la
 * première AFFICHE (plus haute que large) entière à l'écran — le canal ne garde qu'un repère par nom, et la
 * Charade de l'accueil GPUI peut être la vignette 16:9 d'une autre rangée, à moitié hors de la fenêtre.
 */
async function revealCard(app, id) {
  let hit = (await app.ask({ op: "find", name: `card.${id}` })).marks?.[0];
  if (hit) {
    await app.ask({ op: "wheel", x: 720, y: 450, dx: 0, dy: -Math.round(hit.y + hit.height / 2 - 450) });
    await app.ask({ op: "waitCalm", ms: 5000 });
    hit = (await app.ask({ op: "find", name: `card.${id}` })).marks?.[0];
    if (inside(hit)) return hit;
  }
  // Repli : du haut de l'accueil, on descend par pas jusqu'à une affiche entière.
  await app.ask({ op: "go", route: "/" });
  await app.ask({ op: "waitCalm", ms: 9000 });
  for (let step = 0; step < 8; step++) {
    const all = (await app.ask({ op: "find", name: "card." })).marks ?? [];
    const poster = all.filter((m) => m.height > m.width && inside(m)).sort((a, b) => a.y - b.y || a.x - b.x)[0];
    if (poster) return poster;
    await app.ask({ op: "wheel", x: 720, y: 450, dx: 0, dy: -400 });
    await app.ask({ op: "waitCalm", ms: 5000 });
  }
  return null;
}

/** Joue `gesture()` puis sonde `state` jusqu'à `ms` : rend les instants des repères (ms après l'envoi du geste). */
let takeNo = 0;
async function measure(app, gesture, until, ms = 4000, vu = Number(arg("vu", "1200")), label = null) {
  const before = await app.ask({ op: "state" });
  const t0 = performance.now();
  const sent = await gesture();
  if (sent?.ok === false) return { error: sent.error ?? "geste refusé" };
  const marks = {};
  if (vu) {
    // Le VU d'abord (la rafale), puis l'état — le sondage de `state` ne dirait que l'instant de la route.
    const s = await app.ask({ op: "state" });
    if (s.route !== before.route) marks.route = Math.round(performance.now() - t0);
    Object.assign(marks, await visual(app, t0, vu, label && `${label}-${takeNo++}`));
    // Le relevé du socle (`navTimes`, depuis l'appui vu par la racine) : à comparer aux repères VU.
    const nav = await app.ask({ op: "navTimes" });
    if (nav.ok) marks.nav = nav;
    return { marks };
  }
  const hit = (name) => { if (!(name in marks)) marks[name] = Math.round(performance.now() - t0); };
  for (let seen = false; performance.now() - t0 < ms;) {
    const s = await app.ask({ op: "state" });
    if (s.route !== before.route) { hit("route"); seen = true; }
    if (seen && !s.imagesLoading && !s.inFlight) hit("calme-images");
    if (seen && !s.transition) hit("fin-transition");
    if (until(s, marks)) break;
  }
  const trace = await app.ask({ op: "trace" });
  if (trace.ok) marks.trace = trace;
  return { marks };
}

const results = [];
const port = Number(arg("port", "5910"));
// 3. L'ouverture d'un profil (D-8) : une app NEUVE par prise (le sélecteur ne paraît qu'au démarrage).
if (scenes.has("profil")) {
  const adminFile = join(`${process.env.HOME}/.cache/tentacle-coeur/recette/v4`, "session-Knaoxadmin.json");
  await bancSession("Knaoxadmin");
  for (let i = 0; i < repeat; i++) {
    const app = await openApp({ port, session: adminFile, env: [`TENTACLE_THEME=${theme}`, "TENTACLE_LANG=fr"] });
    try {
      await app.ask({ op: "waitCalm", ms: 12000 });
      const tile = (await app.ask({ op: "find", name: "profiles.tile.1" })).marks?.[0];
      if (!tile) { results.push({ scene: "instant-ouverture-profil", error: `pas de « Qui regarde ? » (route ${(await app.ask({ op: "state" })).route})` }); continue; }
      const r = await measure(app, () => app.ask({ op: "click", find: "profiles.tile.1" }), () => true, 4000, 2600, "profil");
      results.push({ scene: "instant-ouverture-profil", ...r });
    } finally {
      await app.close();
    }
  }
}
const app = await openApp({ port, session: sessionFile, env: [`TENTACLE_THEME=${theme}`, "TENTACLE_LANG=fr"] });
try {
  await app.ask({ op: "waitCalm", ms: 12000 });
  const filmsTab = ids.libFilms ? `nav-tab-lib-${ids.libFilms}` : null;
  for (let i = 0; i < repeat; i++) {
    // 1. Onglet « Films » → la bibliothèque.
    await app.ask({ op: "go", route: "/" });
    await app.ask({ op: "waitCalm", ms: 9000 });
    if (filmsTab && scenes.has("bibliotheque")) {
      const r = await measure(app, () => app.ask({ op: "click", find: filmsTab }), (s, m) => "calme-images" in m && "fin-transition" in m, 4000, Number(arg("vu", "1200")), "bibliotheque");
      results.push({ scene: "instant-clic-bibliotheque", ...r });
    }
    // 2. Une affiche de l'accueil → la fiche (la première carte que le canal sait trouver).
    if (!scenes.has("fiche")) continue;
    await app.ask({ op: "go", route: "/" });
    await app.ask({ op: "waitCalm", ms: 9000 });
    // La MÊME carte que la scène de CEF : la 2e affiche de « Derniers ajouts — Films » (Charade au banc).
    const card = await revealCard(app, ids.charade ?? "9308c1b5ece4cbf0b59e051a6f680d6b");
    if (card) {
      const r = await measure(app, () => app.ask({ op: "click", x: card.x + card.width / 2, y: card.y + card.height / 2 }), (s, m) => "calme-images" in m && "fin-transition" in m);
      results.push({ scene: "instant-clic-fiche", card: card.name, ...r });
    } else results.push({ scene: "instant-clic-fiche", error: "la carte de Charade n'est pas trouvable ou pas amenée à l'écran" });
  }
} finally {
  await app.close();
}
mkdirSync(OUT, { recursive: true });
const median = (xs) => { const s = xs.filter((x) => typeof x === "number").sort((a, b) => a - b); return s.length ? s[Math.floor((s.length - 1) / 2)] : null; };
for (const scene of [...new Set(results.map((r) => r.scene))]) {
  const takes = results.filter((r) => r.scene === scene);
  const names = ["route", "vu-debut", "vu-arrivee", "vu-calme"];
  const navNames = ["content", "mainImage", "born", "data", "reveal", "gone"];
  const line = names.map((n) => `${n} ${median(takes.map((t) => t.marks?.[n]))} ms`).join(" · ")
    + " · navTimes " + navNames.map((n) => `${n} ${median(takes.map((t) => t.marks?.nav?.[n]))}`).join("/");
  const errors = takes.filter((t) => t.error).map((t) => t.error);
  appendFileSync(join(OUT, "mesures-gpui.md"), `| ${new Date().toISOString().slice(0, 16)} | tête ${head} | ${scene} | ${takes.length} | ${line} | ${takes.map((t) => (t.marks ? names.map((n) => t.marks[n]).join("/") : "—")).join(" ; ")} | ${errors[0] ?? ""} |\n`);
  console.log(`${scene} : ${line}${errors.length ? ` — ${errors[0]}` : ""}`);
}
process.exit(0);
