#!/usr/bin/env node
// La RÉFÉRENCE partagée de la vague 4 (session `recette`) : pour chaque route du catalogue, la capture de l'app
// CEF figée (1440 × 900, échelle 2), le relevé du DOM (`.dom.json` + `.txt`), l'inventaire des contrôles et les
// ÉTATS (survols, menus, modales…), en sombre ET clair, verre coupé ET allumé.
//
//   node desktop/recette/ref/run.mjs --lot coquille[,comptes…] [--variants sombre-sans-verre,clair-sans-verre]
//        [--only <id,id>] [--port 5781] [--out ~/.cache/tentacle-coeur/reference/cef-0660079d1]
//
// Une app à la fois (verrou `cef-ref.lock`), une séance gardée par compte ; rien n'est écrit dans le dépôt.
import { mkdirSync, readFileSync, writeFileSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { sleep } from "../lib/cdp.mjs";
import { screenLocked } from "../lib/agent.mjs";
import { SERVER, bancSession, launchCef, launchChrome, seed, settle } from "./host.mjs";
import { controlsText, outline } from "./outline.mjs";
import { play, rest } from "./steps.mjs";
import { resolveIds } from "./ids.mjs";
import { LOTS } from "./catalog/index.mjs";
import { dumpKeyframes, dumpTokens } from "./global.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const arg = (name, fallback) => {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 ? process.argv[at + 1] : fallback;
};
const OUT = arg("out", `${process.env.HOME}/.cache/tentacle-coeur/reference/cef-0660079d1`);
const port = Number(arg("port", "5781"));
const lots = arg("lot", "").split(",").filter(Boolean);
const only = arg("only", "").split(",").filter(Boolean);
const ALL = ["sombre-sans-verre", "clair-sans-verre", "sombre-verre", "clair-verre"];
const variants = arg("variants", "all") === "all" ? ALL : arg("variants", "").split(",");
const EXTRACT = readFileSync(join(here, "extract.js"), "utf8");
const DISMISS = `(() => { const d = document.querySelector('[role=dialog]'); if (!d) return null;
  const want = ["Pas maintenant", "Fermer", "Plus tard", "Not now", "Close", "Later", "Passer"];
  const el = [...d.querySelectorAll("button,a")].find((e) => want.some((t) => e.innerText?.trim().startsWith(t) || e.getAttribute("aria-label") === t));
  if (!el) return null; el.click(); return el.innerText?.trim() || el.getAttribute("aria-label"); })()`;
/** Ferme les recouvrements du démarrage (nouveautés, puis l'invitation de la galerie, qui arrive après). */
async function dismissAll(cdp) {
  for (let i = 0, empty = 0; i < 10 && empty < 2; i++) {
    if (await cdp.eval(DISMISS).catch(() => null)) {
      empty = 0;
      await sleep(700);
    } else {
      empty++;
      await sleep(1300);
    }
  }
}
const go = (path) => `(() => { history.pushState({}, "", ${JSON.stringify(path)}); dispatchEvent(new PopStateEvent("popstate")); return true; })()`;
const stamp = () => new Date().toTimeString().slice(0, 8);

const first = LOTS[lots[0]]?.[0];
const routes = lots.flatMap((name) => {
  if (!LOTS[name]) throw new Error(`lot inconnu : ${name} (${Object.keys(LOTS).join(", ")})`);
  return LOTS[name].map((route) => ({ lot: name, account: "Knaoxtest", ...route }));
}).filter((route) => !only.length || only.includes(route.id));
if (!routes.length) {
  console.error(`rien à faire — lots : ${Object.keys(LOTS).join(", ")}`);
  process.exit(2);
}

/** Capture + relevé d'un instant : `<dossier>/<nom>.png`, `.dom.json`, `.txt`. Rend le relevé. */
async function take(host, dir, name) {
  mkdirSync(dir, { recursive: true });
  let shot = "fenêtre";
  // La fenêtre entière (feux, coins, couches natives) tant que l'écran est ouvert ; sinon l'image de la page.
  if (screenLocked() || !host.shot(join(dir, `${name}.png`))) {
    shot = "page (CDP) — sans la bande native";
    const { data } = await host.cdp.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(join(dir, `${name}.png`), Buffer.from(data, "base64"));
  }
  const raw = await host.cdp.eval(EXTRACT);
  const dump = JSON.parse(raw);
  dump.meta.shot = shot;
  dump.meta.capturedAt = new Date().toISOString();
  writeFileSync(join(dir, `${name}.dom.json`), JSON.stringify(dump));
  writeFileSync(join(dir, `${name}.txt`), outline(dump));
  return dump;
}

function note(dir, patch) {
  const file = join(dir, "meta.json");
  const meta = existsSync(file) ? JSON.parse(readFileSync(file, "utf8")) : {};
  const merge = (a, b) => (b && typeof b === "object" && !Array.isArray(b) ? Object.fromEntries([...Object.keys(a ?? {}), ...Object.keys(b)].map((k) => [k, k in b ? merge(a?.[k], b[k]) : a[k]])) : b);
  for (const [k, v] of Object.entries(patch)) meta[k] = merge(meta[k], v);
  writeFileSync(file, JSON.stringify(meta, null, 1));
}

async function capture(host, route, variant, ids, session) {
  const { cdp } = host;
  const path = typeof route.path === "function" ? route.path(ids) : route.path;
  const dir = join(OUT, route.zone, route.id);
  if (path === null || path === undefined) {
    mkdirSync(dir, { recursive: true });
    note(dir, { id: route.id, zone: route.zone, owner: route.owner, title: route.title, missing: route.why ?? "identifiant introuvable au banc" });
    return console.log(`${stamp()} MANQUE  ${route.id} — ${route.why ?? "identifiant introuvable au banc"}`);
  }
  // Une route du lecteur repart de ZÉRO : la reprise du banc avançait d'une passe à l'autre (un épisode de 30 s
  // finissait sous les états). Écrit sur le Jellyfin de BANC seulement (jetable).
  for (const key of route.reset ?? []) {
    if (ids[key]) await fetch(`${process.env.BANC_JF_URL ?? "http://127.0.0.1:5449"}/UserPlayedItems/${ids[key]}?userId=${session.user.Id}`, { method: "DELETE", headers: { "X-Emby-Token": session.token } }).catch(() => null);
  }
  if (!route.stay) {
    await cdp.eval(go(path));
    await settle(cdp, route.wait ?? 700);
    if (!route.keepDialogs) for (let i = 0; i < 5 && (await cdp.eval(DISMISS).catch(() => null)); i++) await sleep(450);
  }
  if (route.dismissAll) {
    await dismissAll(cdp);
    await settle(cdp, 300);
  }
  for (const step of route.pre ?? []) await play(cdp, step);
  const dump = await take(host, join(dir, variant), "page");
  if (variant === ALL[0] || !existsSync(join(dir, "controles.md"))) writeFileSync(join(dir, "controles.md"), controlsText(dump, `${route.title ?? route.id} — ${dump.meta.url} (${variant})`));
  // Une page plus haute que la fenêtre : ses TRANCHES (une capture tous les 800 pt, 12 au plus), puis le relevé
  // de la page ENTIÈRE, une fois les rangées paresseuses montées par le défilement.
  if (route.tiles !== false && dump.meta.page[1] > dump.meta.viewport[1] + 40) {
    for (let y = 800, n = 0; n < 12; y += 800, n++) {
      const reached = await cdp.eval(`(() => { const e = document.scrollingElement ?? document.documentElement; e.scrollTo(0, ${y}); return [Math.round(e.scrollTop), e.scrollHeight - e.clientHeight]; })()`);
      await sleep(650);
      host.shot(join(dir, variant, `page.y${String(reached[0]).padStart(5, "0")}.png`));
      if (reached[0] >= reached[1] - 2) break;
    }
    await settle(cdp, 200);
    const whole = JSON.parse(await cdp.eval(EXTRACT));
    writeFileSync(join(dir, variant, "page-entiere.dom.json"), JSON.stringify(whole));
    writeFileSync(join(dir, variant, "page-entiere.txt"), outline(whole));
    await cdp.eval("(() => { (document.scrollingElement ?? document.documentElement).scrollTo(0, 0); return true; })()");
    await sleep(500);
  }
  const states = {};
  for (const state of route.states ?? []) {
    if (state.variants && !state.variants.includes(variant)) continue;
    let ok = true;
    for (const step of state.steps) {
      if (!(await play(cdp, step))) {
        ok = false;
        break;
      }
    }
    if (ok && state.frames) {
      // Une animation : plusieurs instants après le dernier geste (ms), sans relevé du DOM entre deux.
      let elapsed = 0;
      for (const at of state.frames) {
        await sleep(Math.max(0, at - elapsed));
        elapsed = at;
        host.shot(join(dir, variant, `etat-${state.name}.t${at}.png`));
      }
    }
    if (ok) {
      const d = await take(host, join(dir, variant), `etat-${state.name}`);
      if (variant === ALL[0]) writeFileSync(join(dir, `controles-etat-${state.name}.md`), controlsText(d, `${route.title ?? route.id} — état « ${state.title ?? state.name} » (${variant})`));
    }
    states[state.name] = { title: state.title ?? state.name, [variant]: ok ? "ok" : "manqué (cible introuvable)" };
    for (const step of state.after ?? []) await play(cdp, step);
    if (!state.keep && route.rest !== false) await rest(cdp);
    if (state.reload) {
      // Un vrai remontage de la page : un détour par une route voisine (le routeur ne remonte pas la même adresse).
      await cdp.eval(go(route.account === "aucun" ? (path.startsWith("/login") ? "/register" : "/login") : "/credits"));
      await sleep(500);
      await cdp.eval(go(path));
      await settle(cdp, 500);
    }
    console.log(`${stamp()}   état ${state.name} : ${ok ? "ok" : "MANQUÉ"}`);
  }
  for (const step of route.post ?? []) await play(cdp, step);
  note(dir, { id: route.id, zone: route.zone, owner: route.owner, title: route.title, path: dump.meta.url, asked: path,
    account: route.account, lot: route.lot, notes: route.notes ?? null, shortcuts: route.shortcuts ?? null,
    variants: { [variant]: { at: dump.meta.capturedAt, shot: dump.meta.shot, nodes: dump.meta.nodes, page: dump.meta.page } }, states });
  console.log(`${stamp()} ${variant} ${route.id} → ${dump.meta.url} (${dump.meta.nodes} nœuds${dump.meta.url.split("?")[0] !== path.split("?")[0].split("#")[0] ? ", REDIRIGÉ" : ""})`);
}

dumpKeyframes(OUT);
const accounts = [...new Set(routes.map((r) => r.account))];
for (const glass of [false, true]) {
  const wanted = variants.filter((v) => v.endsWith("-sans-verre") !== glass);
  if (!wanted.length) continue;
  // `--chrome` : l'ancien web du même commit sous Chrome sans tête (sans pont de bureau, sans verre) — pour
  // arpenter une page ou quand l'écran est verrouillé ; jamais la source d'une capture « bureau ».
  let host;
  if (process.argv.includes("--chrome")) {
    if (glass) continue;
    const { startWebServer } = await import("../../../ui/bench/web/server.mjs");
    await startWebServer({ root: `${process.env.HOME}/.cache/tentacle-coeur/perf/web-old-dist`, port: port + 1, upstream: SERVER });
    host = await launchChrome({ port, base: `http://127.0.0.1:${port + 1}` });
  } else {
    host = await launchCef({ port, glass, ...(process.argv.includes("--no-server-url") ? { serverUrl: null } : {}) });
  }
  try {
    for (const account of accounts) {
      const session = account === "aucun" ? null : await bancSession(account);
      const ids = session ? await resolveIds(session) : {};
      for (const variant of wanted) {
        const theme = variant.startsWith("clair") ? "light" : "dark";
        await host.cdp.eval("(() => { localStorage.clear(); sessionStorage.clear(); return true; })()");
        await seed(host.cdp, { session, cookieUrl: process.argv.includes("--chrome") ? `http://127.0.0.1:${port + 1}` : undefined, keys: { tentacle_trailer_previews: "0", tentacle_theme_mode: theme, ...(process.argv.includes("--no-server-url") || process.argv.includes("--chrome") ? {} : { tentacle_server_url: SERVER }) } });
        await host.cdp.eval(`(() => { location.assign("/"); return true; })()`);
        await settle(host.cdp, 1500);
        // Les recouvrements du démarrage se ferment, sauf si la première route les veut (lot « coquille »).
        if (!(first?.keepDialogs && first.stay)) await dismissAll(host.cdp);
        if (session) await dumpTokens(host.cdp, OUT, variant);
        for (const route of routes.filter((r) => r.account === account)) {
          if (route.variants && !route.variants.includes(variant)) continue;
          for (const [k, v] of Object.entries(route.keys ?? {})) await host.cdp.eval(`localStorage.setItem(${JSON.stringify(k)}, ${JSON.stringify(typeof v === "function" ? v(session) : v)})`);
          if (route.reload) {
            await host.cdp.eval(`(() => { location.assign(${JSON.stringify(typeof route.reload === "string" ? route.reload : "/")}); return true; })()`);
            await settle(host.cdp, 1200);
          }
          try {
            await capture(host, route, variant, ids, session);
          } catch (error) {
            console.log(`${stamp()} ÉCHEC ${variant} ${route.id} : ${error.message}`);
          }
        }
      }
    }
  } finally {
    const fronts = await host.close();
    console.log(`${stamp()} premier plan : avant « ${fronts.before} », après « ${fronts.after} »`);
  }
}
process.exit(0);
