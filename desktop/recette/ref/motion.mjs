#!/usr/bin/env node
// Les ANIMATIONS et l'INSTANTANÉ de la référence CEF (session `recette`, vague 4 suite).
//
// Pour chaque scène du catalogue (`motion-catalog.mjs`) : le geste est joué par de VRAIS évènements d'entrée de CDP,
// et pendant `ms` on garde
//   - le FILM de la page (screencast de Chromium : une image par image composée, horodatée à l'arrivée du
//     compositeur) → `f+0123.jpg` (ms après le geste vu par la page) ;
//   - la TRACE image par image (`requestAnimationFrame`) des sondes de la scène : cadre, opacité, transformation,
//     filtre, temps d'une vidéo → `trace.json` (les courbes, à superposer à celles du bureau GPUI) ;
//   - les REPÈRES (`marks`) : la première image où une condition tient (route changée, page d'arrivée dessinée,
//     contenu rempli…) → `resume.json`, et la médiane sur `repeat` essais dans `mesures.md`.
//
//   node desktop/recette/ref/motion.mjs [--only id,id] [--variants sombre-sans-verre,…] [--port 5902] [--repeat 5]
//
// Une app à la fois (verrou de `host.mjs`), arrière-plan, muette ; rien n'est écrit dans le dépôt.
import { appendFileSync, mkdirSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { execFileSync, spawnSync } from "node:child_process";
import { join } from "node:path";
import { sleep } from "../lib/cdp.mjs";
import { SERVER, bancSession, launchCef, launchChrome, pinLanguage, seed, settle } from "./host.mjs";
import { resolveIds } from "./ids.mjs";
import { key, play } from "./steps.mjs";
import { SCENES } from "./motion-catalog.mjs";

const arg = (name, fallback) => {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 ? process.argv[at + 1] : fallback;
};
const OUT = arg("out", `${process.env.HOME}/.cache/tentacle-coeur/reference/cef-0660079d1/anim`);
const port = Number(arg("port", "5902"));
const only = arg("only", "").split(",").filter(Boolean);
const variants = arg("variants", "sombre-sans-verre").split(",");
const repeatAll = arg("repeat", null);
const stamp = () => new Date().toTimeString().slice(0, 8);
const go = (path) => `(() => { history.pushState({}, "", ${JSON.stringify(path)}); dispatchEvent(new PopStateEvent("popstate")); return true; })()`;
const scenes = SCENES.filter((s) => !only.length || only.includes(s.id));
if (!scenes.length) {
  console.error(`aucune scène — ${SCENES.map((s) => s.id).join(", ")}`);
  process.exit(2);
}

/** L'enregistreur posé dans la page : une ligne par image (rAF), l'instant du geste vu par la page. */
const RECORDER = (probes, marks, ms, want) => `(() => {
  const probes = ${JSON.stringify(probes)};
  const marks = ${JSON.stringify(marks.map((m) => ({ name: m.name, js: m.js })))}.map((m) => ({ ...m, fn: new Function("return (" + m.js + ")") }));
  const visible = (e) => { const r = e.getBoundingClientRect(); return r.width > 0 && r.height > 0; };
  const norm = (s) => String(s ?? "").replace(/\\s+/g, " ").trim();
  const pick = (p) => {
    let pool = [...document.querySelectorAll(p.css)].filter(visible);
    if (p.text) pool = pool.filter((e) => norm(e.innerText).startsWith(p.text));
    return pool[p.index ?? 0] ?? null;
  };
  const rec = window.__rec = { epoch0: performance.timeOrigin, input: null, inputType: null, rows: [], hits: {}, done: false };
  const want = ${JSON.stringify(want)};
  const seen = (ev) => { if (rec.input === null && want.includes(ev.type)) { rec.input = ev.timeStamp; rec.inputType = ev.type; } };
  for (const type of ["pointerdown", "keydown", "wheel", "mouseover"]) addEventListener(type, seen, { capture: true, passive: true });
  const t0 = performance.now();
  const frame = (now) => {
    const row = { t: Math.round(now * 10) / 10, path: location.pathname + location.search, p: {} };
    for (const p of probes) {
      const e = pick(p);
      if (!e) continue;
      const r = e.getBoundingClientRect();
      const cs = getComputedStyle(e);
      const v = { r: [r.x, r.y, r.width, r.height].map((n) => Math.round(n * 10) / 10), o: +cs.opacity };
      if (cs.transform !== "none") v.tf = cs.transform;
      if (cs.filter !== "none") v.f = cs.filter;
      if (e.tagName === "VIDEO") v.v = [Math.round(e.currentTime * 1000), e.readyState, e.paused ? 0 : 1];
      if (e.tagName === "IMG") v.img = e.complete && e.naturalWidth > 0 ? 1 : 0;
      row.p[p.name] = v;
    }
    for (const m of marks) if (!(m.name in rec.hits)) { let ok = false; try { ok = !!m.fn(); } catch {} if (ok) rec.hits[m.name] = now; }
    rec.rows.push(row);
    if (now - t0 < ${ms} + 400) requestAnimationFrame(frame); else rec.done = true;
  };
  requestAnimationFrame(frame);
  return true;
})()`;

/** L'évènement qui date le geste : l'appui d'un clic, la touche, la molette, sinon l'entrée du pointeur (survol). */
const inputOf = (scene) => {
  const last = scene.gesture.at(-1);
  if (scene.input) return [scene.input];
  if (last.click !== undefined) return ["pointerdown"];
  if (last.key !== undefined) return ["keydown"];
  if (last.wheel !== undefined) return ["wheel"];
  return ["mouseover"];
};

/** Une prise : pose l'enregistreur et le film, joue le geste, garde `ms`, rend { frames, rec }. */
async function record(cdp, scene, dir) {
  const frames = [];
  const onFrame = (params) => {
    frames.push({ ts: params.metadata.timestamp * 1000, data: params.data });
    cdp.send("Page.screencastFrameAck", { sessionId: params.sessionId }).catch(() => null);
  };
  cdp.on("Page.screencastFrame", onFrame);
  // `scene.network` (motif) : les requêtes qui y répondent, EXPURGÉES (jamais une valeur de jeton) — adresse, en-têtes
  // d'authentification présents, cookie ou non, statut. Pour D-19 : comment CEF demande les vignettes du trickplay.
  const net = [];
  const netOn = scene.network ? new RegExp(scene.network) : null;
  const redact = (u) => u.replace(/(api_key|ApiKey|token|X-Emby-Token)=[^&]+/gi, "$1=<jeton>");
  const onReq = (e) => {
    if (!netOn?.test(e.request.url)) return;
    const h = Object.fromEntries(Object.entries(e.request.headers ?? {}).map(([k, v]) => [k.toLowerCase(), v]));
    net.push({ id: e.requestId, t: Date.now(), method: e.request.method, url: redact(e.request.url),
      auth: Object.keys(h).filter((k) => /authorization|x-emby|x-mediabrowser|cookie/.test(k)).map((k) => (k === "authorization" ? `authorization: ${String(h[k]).split(/[ ,]/)[0]} …` : k)) });
  };
  const onExtra = (e) => {
    const row = net.find((n) => n.id === e.requestId);
    if (row) row.extra = Object.keys(e.headers ?? {}).map((k) => k.toLowerCase()).filter((k) => /authorization|x-emby|cookie/.test(k));
  };
  const onRes = (e) => { const row = net.find((n) => n.id === e.requestId); if (row) row.status = e.response.status; };
  if (netOn) {
    await cdp.send("Network.enable");
    cdp.on("Network.requestWillBeSent", onReq);
    cdp.on("Network.requestWillBeSentExtraInfo", onExtra);
    cdp.on("Network.responseReceived", onRes);
  }
  await cdp.send("Page.startScreencast", { format: "jpeg", quality: 72, maxWidth: 1440, maxHeight: 900, everyNthFrame: 1 });
  await sleep(250);
  const recorder = RECORDER(scene.probes ?? [], scene.marks ?? [], scene.ms ?? 1500, inputOf(scene));
  // `scene.reload` : le geste RECHARGE la page (ouverture d'un profil : `location.assign`) — l'enregistreur est posé aussi
  // sur le document suivant, et le geste est daté par le banc (horloge murale juste avant l'envoi).
  let onNewDoc = null;
  if (scene.reload) {
    await cdp.send("Page.enable").catch(() => null); // sans lui, CEF ne pose pas le script sur le document suivant
    onNewDoc = (await cdp.send("Page.addScriptToEvaluateOnNewDocument", { source: recorder })).identifier;
  }
  await cdp.eval(recorder);
  const sentAt = Date.now();
  for (const step of scene.gesture) {
    if (!(await play(cdp, { wait: 0, ...step }))) {
      await cdp.send("Page.stopScreencast").catch(() => null);
      return { frames: [], error: `cible du geste introuvable : ${JSON.stringify(step).slice(0, 160)}` };
    }
  }
  await sleep((scene.ms ?? 1500) + 500);
  await cdp.send("Page.stopScreencast").catch(() => null);
  cdp.handlers.set("Page.screencastFrame", (cdp.handlers.get("Page.screencastFrame") ?? []).filter((cb) => cb !== onFrame));
  if (netOn) {
    await cdp.send("Network.disable").catch(() => null);
    for (const [ev, cb] of [["Network.requestWillBeSent", onReq], ["Network.requestWillBeSentExtraInfo", onExtra], ["Network.responseReceived", onRes]]) cdp.handlers.set(ev, (cdp.handlers.get(ev) ?? []).filter((f) => f !== cb));
  }
  const rec = await cdp.eval("(() => { const r = window.__rec; return r ? { epoch0: r.epoch0, input: r.input, inputType: r.inputType, rows: r.rows, hits: r.hits } : null; })()");
  if (onNewDoc) await cdp.send("Page.removeScriptToEvaluateOnNewDocument", { identifier: onNewDoc }).catch(() => null);
  if (!rec || (rec.input === null && !scene.reload)) return { frames, rec, error: "le geste n'a pas atteint la page" };
  // Rechargée : l'instant du geste vient du banc (`sentAt`), les repères du nouveau document sont ramenés à lui.
  const inputEpoch = rec.input !== null ? rec.epoch0 + rec.input : sentAt;
  const rel = (t) => Math.round(rec.epoch0 + t - inputEpoch);
  const out = {
    inputType: rec.inputType,
    marks: Object.fromEntries(Object.entries(rec.hits).map(([k, v]) => [k, Math.max(0, rel(v))])),
    rows: rec.rows.filter((r) => rel(r.t) >= -50).map((r) => ({ ...r, t: rel(r.t) })),
    frames: frames.map((f) => Math.round(f.ts - inputEpoch)),
    network: net.map(({ id, t, ...rest }) => ({ at: Math.round(t - inputEpoch), ...rest })),
  };
  const keep = !!dir;
  if (scene.visual && !dir) dir = join(OUT, ".prise-tmp");
  if (dir) {
    rmSync(dir, { recursive: true, force: true });
    mkdirSync(dir, { recursive: true });
    for (const f of frames) {
      const at = Math.round(f.ts - inputEpoch);
      if (at < -100 || at > (scene.ms ?? 1500) + 300) continue;
      writeFileSync(join(dir, `f${at < 0 ? "-" : "+"}${String(Math.abs(at)).padStart(4, "0")}.jpg`), Buffer.from(f.data, "base64"));
    }
    // La PLANCHE : 12 images réparties sur la scène, légendées par leur instant (ms après le geste).
    const files = readdirSync(dir).filter((f) => /^f[+-]\d+\.jpg$/.test(f)).sort((a, b) => Number(a.slice(1, -4)) - Number(b.slice(1, -4)));
    const picks = files.length <= 12 ? files : Array.from({ length: 12 }, (_, k) => files[Math.round((k * (files.length - 1)) / 11)]);
    // Recadrée sur l'union des cadres des sondes (+ 60 pt), si elle est plus petite que la fenêtre.
    const boxes = out.rows.flatMap((r) => Object.values(r.p).map((v) => v.r)).filter((b) => b && b[2] > 0 && b[2] < 1400);
    let crop = null;
    if (boxes.length) {
      const x0 = Math.max(0, Math.min(...boxes.map((b) => b[0])) - 60), y0 = Math.max(0, Math.min(...boxes.map((b) => b[1])) - 60);
      const x1 = Math.min(1440, Math.max(...boxes.map((b) => b[0] + b[2])) + 60), y1 = Math.min(900, Math.max(...boxes.map((b) => b[1] + b[3])) + 60);
      if (scene.crop !== false && (x1 - x0) * (y1 - y0) < 1440 * 900 * 0.6) crop = [x0, y0, x1 - x0, y1 - y0].map(Math.round);
    }
    try {
      const args = picks.flatMap((f) => ["-label", `${Number(f.slice(1, -4))} ms`, crop ? `${join(dir, f)}[${crop[2]}x${crop[3]}+${crop[0]}+${crop[1]}]` : join(dir, f)]);
      execFileSync("montage", [...args, "-tile", "4x", "-geometry", crop ? "+4+4" : "480x300+4+4", "-font", "/System/Library/Fonts/Supplemental/Arial.ttf", "-pointsize", "16", "-background", "#222", "-fill", "white", join(dir, "planche.jpg")], { stdio: "ignore" });
    } catch { /* montage absent : les images suffisent */ }
    if (scene.visual) Object.assign(out.marks, visualMarks(dir, files));
    if (!keep) { rmSync(dir, { recursive: true, force: true }); return out; }
    writeFileSync(join(dir, "trace.json"), JSON.stringify({ scene: scene.id, title: scene.title, inputType: out.inputType, marks: out.marks, network: out.network, frames: out.frames, rows: out.rows }));
  }
  return out;
}

/** Remet la page au repos SANS Échap à vide (vu sous Chrome : Échap sur l'accueil laisse ses rangées non chargées). */
async function rest(cdp) {
  await cdp.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 899, button: "none" });
  if (await cdp.eval("!!document.querySelector('[role=dialog], [role=menu], [role=listbox]')")) await key(cdp, "Escape");
  await sleep(150);
  await cdp.eval("(() => { (document.scrollingElement ?? document.documentElement).scrollTo(0, 0); document.activeElement?.blur?.(); return true; })()");
  await sleep(250);
}

/**
 * Les repères VISUELS d'une prise (ce que l'œil voit, pas le DOM) : distance RMSE de chaque image à la DERNIÈRE image
 * de la scène (réduites à 240 px) — `vu-debut` : la première image qui a bougé (distance < 90 % de celle du geste),
 * `vu-arrivee` : la première sous 0,10 (la page d'arrivée se lit), `vu-calme` : la première sous 0,01 (animation finie).
 */
export function visualMarks(dir, files) {
  const at = (f) => Number(f.slice(1, -4));
  const list = files.filter((f) => at(f) >= 0);
  if (list.length < 3) return {};
  const last = join(dir, list.at(-1));
  // `magick compare` écrit la mesure sur stderr, en code 0 (identiques) comme en code 1 : lue dans les deux cas
  // (avant le 16/11, une image IDENTIQUE à la dernière donnait NaN et son repère était sauté).
  const dist = (f) => {
    const run = spawnSync("magick", ["compare", "-metric", "RMSE", join(dir, f), "-resize", "240x", last, "-resize", "240x", "null:"], { encoding: "utf8" });
    return Number(/\(([0-9.e-]+)\)/.exec(`${run.stderr ?? ""}${run.stdout ?? ""}`)?.[1] ?? NaN);
  };
  const d0 = dist(list[0]);
  const marks = {};
  for (const f of list) {
    const d = dist(f);
    if (!("vu-debut" in marks) && d < d0 * 0.9) marks["vu-debut"] = at(f);
    if (!("vu-arrivee" in marks) && d < 0.1) marks["vu-arrivee"] = at(f);
    if (d < 0.01) { marks["vu-calme"] = at(f); break; }
  }
  return marks;
}

const median = (xs) => {
  const s = xs.filter((x) => typeof x === "number").sort((a, b) => a - b);
  return s.length ? s[Math.floor((s.length - 1) / 2)] : null;
};
const SUMMARY = join(OUT, process.argv.includes("--chrome") ? "mesures-chrome-essai.md" : "mesures.md");
mkdirSync(OUT, { recursive: true });

for (const glass of [false, true]) {
  const wanted = variants.filter((v) => v.endsWith("-sans-verre") !== glass);
  if (!wanted.length) continue;
  // `--chrome` : le web du même commit sous Chrome sans tête — pour mettre une scène au point, jamais une mesure.
  const chrome = process.argv.includes("--chrome");
  if (chrome && glass) continue;
  let host;
  if (chrome) {
    const { startWebServer } = await import("../../../ui/bench/web/server.mjs");
    await startWebServer({ root: `${process.env.HOME}/.cache/tentacle-coeur/perf/web-old-dist`, port: port + 1, upstream: SERVER });
    host = await launchChrome({ port, base: `http://127.0.0.1:${port + 1}` });
    await pinLanguage(host.cdp);
  } else host = await launchCef({ port, glass });
  try {
    const sessions = {};
    for (const variant of wanted) {
      const theme = variant.startsWith("clair") ? "light" : "dark";
      let current = null;
      for (const scene of scenes) {
        const account = scene.account ?? "Knaoxtest";
        sessions[account] ??= await bancSession(account);
        const session = sessions[account];
        const ids = await resolveIds(session);
        const boot = async () => {
          await host.cdp.eval("(() => { localStorage.clear(); sessionStorage.clear(); return true; })()");
          const keys = { tentacle_trailer_previews: "0", tentacle_theme_mode: theme, tentacle_server_url: session.server, ...(scene.keys ? Object.fromEntries(Object.entries(scene.keys).map(([k, v]) => [k, typeof v === "function" ? v(session) : v])) : {}) };
          if (chrome) delete keys.tentacle_server_url;
          await seed(host.cdp, { session, keys, cookieUrl: chrome ? `http://127.0.0.1:${port + 1}` : undefined });
          await host.cdp.eval(`(() => { location.assign(${JSON.stringify(scene.boot ?? "/")}); return true; })()`);
          await settle(host.cdp, 1200);
          // Comme `run.mjs` : les clés de la scène reposées APRÈS un premier démarrage, puis un rechargement (sans quoi
          // le profil retenu, `tentacle_profile_launch_stay`, est ignoré et « Qui regarde ? » s'ouvre).
          if (scene.keys) {
            await seed(host.cdp, { keys: Object.fromEntries(Object.entries(scene.keys).map(([k, v]) => [k, typeof v === "function" ? v(session) : v])) });
            await host.cdp.eval(`(() => { location.assign(${JSON.stringify(scene.boot ?? "/")}); return true; })()`);
            await settle(host.cdp, 1200);
          }
          if (!scene.keepDialogs) for (let i = 0; i < 6; i++) {
            const closed = await host.cdp.eval(`(() => { const d = document.querySelector('[role=dialog]'); if (!d) return null; const el = [...d.querySelectorAll("button,a")].find((e) => ["Pas maintenant", "Fermer", "Plus tard"].some((t) => e.innerText?.trim().startsWith(t) || e.getAttribute("aria-label") === t)); if (!el) return null; el.click(); return true; })()`).catch(() => null);
            await sleep(closed ? 700 : 1200);
          }
        };
        const key = `${account}:${variant}:${JSON.stringify(scene.keys ?? {})}`;
        if (current !== key && !scene.fresh) {
          current = key;
          await boot();
        }
        const repeat = Number(repeatAll ?? scene.repeat ?? 1);
        const takes = [];
        for (let i = 0; i < repeat; i++) {
          if (scene.fresh) {
            current = null;
            await boot();
          }
          const path = typeof scene.path === "function" ? scene.path(ids) : scene.path;
          if (path === null) break;
          if (path !== undefined && (await host.cdp.eval("location.pathname + location.search")) !== path) {
            await host.cdp.eval(go(path));
            await settle(host.cdp, scene.wait ?? 600);
          }
          for (const step of scene.pre ?? []) await play(host.cdp, step);
          await rest(host.cdp).catch(() => null);
          for (const step of scene.preAfterRest ?? []) await play(host.cdp, step);
          if (process.env.MOTION_DEBUG) console.log("avant le geste :", await host.cdp.eval("location.pathname + ' tiles=' + document.querySelectorAll('.media-tile').length + ' tabs=' + document.querySelectorAll('[data-season-tabs] [role=tab]').length + ' arrows=' + document.querySelectorAll('.lgp-edge-arrow').length + ' y=' + Math.round((document.scrollingElement ?? document.documentElement).scrollTop) + ' | ' + [...document.querySelectorAll('section[aria-label]')].map(e=>e.getAttribute('aria-label').slice(0,22)+':'+e.querySelectorAll('*').length+'@'+Math.round(e.getBoundingClientRect().y)).join(' ; ') + ' | dialog=' + !!document.querySelector('[role=dialog]') + ' | ' + document.body.innerText.slice(0, 160).replace(/\\s+/g, ' ')"));
          const dir = i === 0 ? join(OUT, scene.id, variant) : null;
          const take = await record(host.cdp, scene, dir);
          takes.push(take);
          console.log(`${stamp()} ${variant} ${scene.id} #${i + 1} : ${take.error ?? Object.entries(take.marks).map(([k, v]) => `${k}=${v}`).join(" ")} (${take.frames.length} images)`);
          for (const step of scene.after ?? []) await play(host.cdp, step);
          await rest(host.cdp).catch(() => null);
        }
        if (!takes.length) continue;
        const names = [...new Set(takes.flatMap((t) => Object.keys(t.marks ?? {})))].concat((scene.marks ?? []).map((m) => m.name)).filter((v, i, a) => a.indexOf(v) === i);
        const line = names.map((n) => `${n} ${median(takes.map((t) => t.marks?.[n]))} ms`).join(" · ");
        appendFileSync(SUMMARY, `| ${new Date().toISOString().slice(0, 16)} | ${scene.id} | ${variant} | ${takes.length} | ${line} | ${takes.map((t) => Object.values(t.marks ?? {}).join("/")).join(" ; ")} |\n`);
      }
    }
  } finally {
    const fronts = await host.close();
    console.log(`${stamp()} premier plan : avant « ${fronts.before} », après « ${fronts.after} »`);
  }
}
process.exit(0);
