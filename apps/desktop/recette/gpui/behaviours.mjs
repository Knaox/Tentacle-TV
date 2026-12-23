#!/usr/bin/env node
// Les COMPORTEMENTS de la liste d'acceptation sur le bureau GPUI (session `recette`, deuxième tour) — chaque épreuve
// rend des faits (repères du canal, route, défilement, trace `[aperçu]` du kit) et des captures SYSTÈME à juger contre
// CEF, jamais un « fait » sur parole :
//   d15 : onglets de la barre et « Plus » (rien de musical), `/library/<Musique>` → introuvable (serveur ET direct) ;
//   d13 : molette posée SUR la mini-carte d'un aperçu → la page défile ;
//   d12 : « Lire » pendant un aperçu → lecteur, aperçu rendu (trace), rien qui reprend au retour ;
//   d4  : aperçu qui joue, puis navigation par un onglet → aperçu rendu ;
//   d18 : « Qui regarde ? » avec « ne plus demander » coché → menu du compte : « Changer de profil » ;
//   d10 : fiche d'une série : bande des saisons et générique survolés (flèches, bords fondus).
//
//   node apps/desktop/recette/gpui/behaviours.mjs [--only d15,d13,…] [--mode serveur|direct] [--port 5915]
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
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
const mode = arg("mode", "serveur");
const OUT = arg("out", `${process.env.HOME}/.cache/tentacle-coeur/reference/cef-0660079d1/anim/gpui-comportements/${mode}`);
mkdirSync(OUT, { recursive: true });
const only = new Set(arg("only", "d15,d13,d12,d4,d18,d10,d11").split(","));
const port = Number(arg("port", "5915"));
const ids = await resolveIds(await bancSession("Knaoxtest"));
// L'invitation de la galerie d'avatars (une fois par sujet et par appareil) s'ouvrirait sur chaque profil jetable et
// prendrait la molette : elle est marquée déjà vue pour le compte du banc (`tentacle_avatar_invite_seen`).
const quiet = (raw) => ({ ...raw, storage: { ...(raw.storage ?? {}), tentacle_avatar_invite_seen: JSON.stringify([raw.user?.Id].filter(Boolean)) } });
const base = quiet(JSON.parse(readFileSync(join(KEEP, mode === "direct" ? "session-direct-Knaoxtest.json" : "session-Knaoxtest.json"), "utf8")));
const plainSession = join(KEEP, `session-calme-${mode}.json`);
writeFileSync(plainSession, JSON.stringify(base), { mode: 0o600 });
const previewSession = join(KEEP, `session-apercu-${mode}.json`);
writeFileSync(previewSession, JSON.stringify({ ...base, storage: { ...(base.storage ?? {}), tentacle_trailer_previews: "1" } }), { mode: 0o600 });
const facts = {};
const inside = (m) => m && m.x >= 0 && m.x + m.width <= 1440 && m.y > 60 && m.y + m.height < 900;
const names = async (app, prefix) => ((await app.ask({ op: "find", name: prefix })).marks ?? []);
const shot = (app, name) => { const file = join(OUT, `${name}.png`); captureWindow(app.pid, file); return file; };
const previewLines = (app) => { try { return readFileSync(app.journal, "utf8").split("\n").filter((l) => l.includes("[aperçu]")); } catch { return []; } };

async function poster(app) {
  for (let step = 0; step < 8; step++) {
    const all = await names(app, "card.");
    const hit = all.filter((m) => m.height > m.width && inside(m) && !m.name.includes(".mini")).sort((a, b) => a.y - b.y || a.x - b.x)[1];
    if (hit) return hit;
    await app.ask({ op: "wheel", x: 720, y: 450, dx: 0, dy: -400 });
    await app.ask({ op: "waitCalm", ms: 5000 });
  }
  return null;
}
/** Survole l'affiche jusqu'à la vidéo de sa mini-carte (ou `ms`) ; rend la mini-carte. */
async function hoverUntilVideo(app, card, ms = 6000) {
  await app.ask({ op: "pointer", x: Math.round(card.x + card.width / 2), y: Math.round(card.y + card.height / 2) });
  const t0 = performance.now();
  let mini = null;
  while (performance.now() - t0 < ms) {
    const all = await names(app, "card.");
    mini = all.find((m) => m.name.endsWith(".mini")) ?? mini;
    if (all.some((m) => m.name.endsWith(".mini.video"))) return { mini, video: Math.round(performance.now() - t0) };
    await wait(30);
  }
  return { mini, video: null };
}

async function withApp(session, env, run) {
  const app = await openApp({ port, session, env: ["TENTACLE_THEME=dark", "TENTACLE_LANG=fr", "TENTACLE_PREVIEW_TRACE=1", ...env] });
  try {
    await app.ask({ op: "waitCalm", ms: 12000 });
    await run(app);
  } finally {
    await app.close();
  }
  return app;
}

if (only.has("d15")) {
  await withApp(plainSession, [], async (app) => {
    facts.d15 = { tabs: (await names(app, "nav-")).map((m) => m.name) };
    shot(app, "d15-barre");
    // La barre du haut et son menu « Plus » ont laissé la place à la colonne : on ouvre sa personnalisation.
    const customize = (await names(app, "nav-customize"))[0];
    if (customize) {
      await app.ask({ op: "click", find: "nav-customize" });
      await wait(700);
      shot(app, "d15-personnaliser");
      await app.ask({ op: "key", key: "escape" });
      await wait(400);
    }
    if (ids.libMusique) {
      await app.ask({ op: "go", route: `/library/${ids.libMusique}` });
      await app.ask({ op: "waitCalm", ms: 8000 });
      facts.d15.musicRoute = { notFound: (await names(app, "library.notFound")).length > 0, route: (await app.ask({ op: "state" })).route };
      shot(app, "d15-musique-adresse");
    }
  });
}

if (only.has("d13") || only.has("d12") || only.has("d4")) {
  const app = await withApp(previewSession, [], async (app) => {
    const card = await poster(app);
    if (!card) { facts.preview = { error: "aucune affiche entière" }; return; }
    if (only.has("d13")) {
      const { mini, video } = await hoverUntilVideo(app, card);
      const before = (await app.ask({ op: "state" })).scrollTop;
      const at = mini ?? card;
      await app.ask({ op: "wheel", x: Math.round(at.x + at.width / 2), y: Math.round(at.y + at.height / 2), dx: 0, dy: -200 });
      await wait(700);
      const after = (await app.ask({ op: "state" })).scrollTop;
      facts.d13 = { card: card.name, mini: mini && { w: mini.width, h: mini.height }, video, scrollBefore: before, scrollAfter: after };
      shot(app, "d13-apres-molette");
      await app.ask({ op: "pointer", x: 700, y: 880 });
      await app.ask({ op: "go", route: "/" });
      await app.ask({ op: "waitCalm", ms: 8000 });
    }
    if (only.has("d12")) {
      const again = await poster(app);
      const { mini, video } = await hoverUntilVideo(app, again);
      const mark = (lines) => lines.length;
      const linesBefore = mark(previewLines(app));
      shot(app, "d12-apercu");
      // « Lire » de la mini-carte : la touche Entrée lance la lecture de la carte survolée faute de repère du bouton ;
      // repli : le clic sur la mini-carte (la référence : clic = lecture sur la mini-carte).
      const play = (await names(app, "card.")).find((m) => /mini\.(play|lire)/.test(m.name));
      if (play) await app.ask({ op: "click", x: play.x + play.width / 2, y: play.y + play.height / 2 });
      else if (mini) await app.ask({ op: "click", x: Math.round(mini.x + mini.width / 2), y: Math.round(mini.y + mini.height * 0.35) });
      await wait(2500);
      const route = (await app.ask({ op: "state" })).route;
      const after = previewLines(app).slice(linesBefore);
      shot(app, "d12-lecteur");
      await app.ask({ op: "key", key: "escape" });
      await wait(2500);
      const back = (await app.ask({ op: "state" })).route;
      await wait(2000);
      const miniBack = (await names(app, "card.")).filter((m) => m.name.includes(".mini")).map((m) => m.name);
      shot(app, "d12-retour");
      facts.d12 = { video, clickedPlay: Boolean(play), route, back, miniAfterBack: miniBack, trace: after.filter((l) => /rendu|fermée|lecteur/.test(l)).slice(0, 6) };
      await app.ask({ op: "go", route: "/" });
      await app.ask({ op: "waitCalm", ms: 8000 });
    }
    if (only.has("d4")) {
      const again = await poster(app);
      const { video } = await hoverUntilVideo(app, again);
      const linesBefore = previewLines(app).length;
      const tab = ids.libFilms ? `nav-tab-lib-${ids.libFilms}` : "nav-search";
      await app.ask({ op: "click", find: tab });
      await wait(2500);
      const after = previewLines(app).slice(linesBefore);
      facts.d4 = { video, tab, route: (await app.ask({ op: "state" })).route, mini: (await names(app, "card.")).filter((m) => m.name.includes(".mini")).map((m) => m.name), trace: after.slice(0, 8) };
      shot(app, "d4-apres-onglet");
    }
  });
  facts.previewTrace = previewLines(app).slice(-Number(arg("trace", "40")));
}

if (only.has("d11") && mode === "serveur") {
  // D-11 : la carte d'un ÉPISODE (rangée « Là où vous en étiez », 16:9) joue la bande-annonce de SA saison, comme CEF :
  // la vidéo que le lecteur de la mini-carte ouvre (trace `lecteur : … ← <id>`) contre ce que le serveur rend pour
  // l'épisode (la demande de CEF) et pour la série (l'ancien défaut : la saison 1).
  const auth = { authorization: `Bearer ${base.token}` };
  const jf = async (path) => (await fetch(`http://127.0.0.1:5449${path}`, { headers: { "X-Emby-Token": base.token } })).json();
  const ask = async (itemId) => { const r = await fetch(`${base.server}/api/trailers/preview?itemId=${itemId}&lang=fr`, { headers: auth }); return r.ok ? JSON.stringify(await r.json()) : `HTTP ${r.status}`; };
  const app = await withApp(previewSession, [], async (app) => {
    // La rangée des épisodes (« Là où vous en étiez ») est sous la bannière : on descend jusqu'à elle.
    let landscape = [];
    for (let step = 0; step < 6 && !landscape.length; step++) {
      landscape = (await names(app, "card.")).filter((m) => m.width > m.height && inside(m) && !m.name.includes(".mini"));
      if (!landscape.length) { await app.ask({ op: "wheel", x: 720, y: 450, dx: 0, dy: -300 }); await app.ask({ op: "waitCalm", ms: 4000 }); }
    }
    facts.d11 = [];
    for (const card of landscape.slice(0, 3)) {
      const id = card.name.slice(5);
      const item = await jf(`/Items/${id}?userId=${base.user.Id}`).catch(() => ({}));
      if (item.Type !== "Episode") continue;
      const before = previewLines(app).length;
      const { video } = await hoverUntilVideo(app, card, 8000);
      const played = previewLines(app).slice(before).find((l) => l.includes("lecteur :"))?.replace(/^.*←\s*/, "") ?? null;
      facts.d11.push({ title: `${item.SeriesName} S${item.ParentIndexNumber}E${item.IndexNumber} ${item.Name}`, video, played,
        episode: (await ask(id)).slice(0, 300), series: (await ask(item.SeriesId)).slice(0, 300) });
      shot(app, `d11-${id.slice(0, 8)}`);
      await app.ask({ op: "pointer", x: 700, y: 880 });
      await wait(2000);
    }
  });
}

if (only.has("d18")) {
  const adminFile = join(KEEP, "session-Knaoxadmin.json");
  await bancSession("Knaoxadmin");
  await withApp(adminFile, [], async (app) => {
    const stay = (await names(app, "profiles.stay"))[0];
    if (!stay) { facts.d18 = { error: `pas de « Qui regarde ? » (route ${(await app.ask({ op: "state" })).route})` }; return; }
    await app.ask({ op: "click", find: "profiles.stay" });
    await wait(300);
    shot(app, "d18-case");
    await app.ask({ op: "click", find: "profiles.tile.1" });
    await wait(2500);
    await app.ask({ op: "waitCalm", ms: 8000 });
    await app.ask({ op: "click", find: "nav-avatar" });
    await wait(800);
    shot(app, "d18-menu");
    facts.d18 = { route: (await app.ask({ op: "state" })).route, menu: "voir d18-menu.png" };
  });
}

if (only.has("d10") && ids.serie) {
  await withApp(plainSession, [], async (app) => {
    await app.ask({ op: "go", route: `/media/${ids.serie}` });
    await app.ask({ op: "waitCalm", ms: 9000 });
    await wait(1200);
    shot(app, "d10-fiche-serie");
    // La bande des saisons et les épisodes sont sous la ligne de flottaison : un repère n'existe qu'une fois peint.
    for (let step = 0; step < 6 && !(await names(app, "episode.")).some(inside); step++) {
      await app.ask({ op: "wheel", x: 720, y: 450, dx: 0, dy: -350 });
      await app.ask({ op: "waitCalm", ms: 4000 });
    }
    shot(app, "d10-saisons");
    const seasons = await names(app, "season.");
    const episodes = await names(app, "episode.");
    facts.d10 = { seasons: seasons.length, episodes: episodes.length };
    const ep = episodes.find(inside);
    if (ep) {
      await app.ask({ op: "pointer", x: Math.round(ep.x + ep.width / 2), y: Math.round(ep.y + ep.height / 2) });
      await wait(700);
      shot(app, "d10-episodes-survol");
    }
    const s = seasons.find(inside);
    if (s) {
      await app.ask({ op: "pointer", x: Math.round(s.x + s.width / 2), y: Math.round(s.y + s.height / 2) });
      await wait(700);
      shot(app, "d10-saisons-survol");
    }
  });
}

writeFileSync(join(OUT, "faits.json"), JSON.stringify(facts, null, 1));
console.log(JSON.stringify(facts, null, 1));
process.exit(0);
