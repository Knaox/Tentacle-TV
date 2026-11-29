#!/usr/bin/env node
// Sonde d'UNE page de la référence (session `recette`) : ouvre l'app CEF figée, joue des étapes, imprime les
// contrôles visibles après chacune — pour écrire les états du catalogue sans deviner les sélecteurs.
//
//   node desktop/recette/ref/probe.mjs --route /watch/<id> [--account Knaoxtest] [--glass] [--shots <dossier>]
//        --steps '[{"move":[700,500]},{"click":{"label":"Pistes"}}]'
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { sleep } from "../lib/cdp.mjs";
import { SERVER, bancSession, launchCef, seed, settle } from "./host.mjs";
import { resolveIds } from "./ids.mjs";
import { play } from "./steps.mjs";

const arg = (name, fallback) => {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 ? process.argv[at + 1] : fallback;
};
const account = arg("account", "Knaoxtest");
const steps = JSON.parse(arg("steps", "[]"));
const shots = arg("shots", "");
const session = account === "aucun" ? null : await bancSession(account);
const ids = session ? await resolveIds(session) : {};
const route = arg("route", "/").replace(/\{(\w+)\}/g, (_, k) => ids[k] ?? "inconnu");
const host = await launchCef({ port: Number(arg("port", "5782")), glass: process.argv.includes("--glass") });
const { cdp } = host;
const LIST = `(() => { const lab = (e) => (e.getAttribute("aria-label") || e.innerText || e.getAttribute("title") || "").replace(/\\s+/g, " ").trim().slice(0, 50);
  const vis = (e) => { const r = e.getBoundingClientRect(); return r.width > 0 && r.height > 0; };
  return [...document.querySelectorAll("button, [role], input, select, textarea, a[href]")].filter(vis).filter((e) => !${JSON.stringify(arg("skip-top", "") !== "")} || e.getBoundingClientRect().top > 100)
    .map((e) => { const r = e.getBoundingClientRect(); return e.tagName.toLowerCase() + (e.getAttribute("role") ? "[" + e.getAttribute("role") + "]" : "") + " « " + lab(e) + " » @" + Math.round(r.x) + "," + Math.round(r.y) + " " + Math.round(r.width) + "×" + Math.round(r.height); }).slice(0, ${Number(arg("max", "70"))}).join("\\n"); })()`;
try {
  await seed(cdp, { session, keys: { tentacle_trailer_previews: arg("previews", "0"), tentacle_theme_mode: arg("theme", "dark"), tentacle_server_url: SERVER, ...JSON.parse(arg("keys", "{}")) } });
  await cdp.eval(`(() => { location.assign("/"); return true; })()`);
  await settle(cdp, 1500);
  for (let i = 0, empty = 0; i < 10 && empty < 2; i++) {
    const closed = await cdp.eval(`(() => { const d = document.querySelector('[role=dialog]'); if (!d) return null; const el = [...d.querySelectorAll("button")].find((e) => ["Pas maintenant", "Fermer"].some((t) => e.innerText?.trim().startsWith(t) || e.getAttribute("aria-label") === t)); el?.click(); return !!el; })()`);
    empty = closed ? 0 : empty + 1;
    await sleep(closed ? 700 : 1300);
  }
  await cdp.eval(`(() => { history.pushState({}, "", ${JSON.stringify(route)}); dispatchEvent(new PopStateEvent("popstate")); return true; })()`);
  await settle(cdp, Number(arg("wait", "1500")));
  console.log(`# ${await cdp.eval("location.pathname + location.search")}\n${await cdp.eval(LIST)}`);
  let n = 0;
  for (const step of steps) {
    const ok = await play(cdp, step);
    n++;
    console.log(`\n# étape ${n} ${JSON.stringify(step)} : ${ok ? "ok" : "CIBLE INTROUVABLE"} — ${await cdp.eval("location.pathname + location.search")}`);
    if (step.list !== false) console.log(await cdp.eval(LIST));
    if (shots) {
      mkdirSync(shots, { recursive: true });
      host.shot(join(shots, `${String(n).padStart(2, "0")}.png`));
    }
  }
} finally {
  await host.close();
}
process.exit(0);
