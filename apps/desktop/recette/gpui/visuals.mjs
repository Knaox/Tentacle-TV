#!/usr/bin/env node
// Captures SYSTÈME du deuxième tour à juger contre CEF, une app par variante (paquet agent, arrière-plan, muet) :
//   fiche  : haut de la fiche de Metropolis (rangée d'actions : « Bande-annonce », « Regarder ensemble ») ;
//   verre  : menu « Plus » ouvert, verre allumé (d'office) puis coupé (`TENTACLE_LIQUID_GLASS=off`), sombre et clair
//            (D-6 ; fenêtre INACTIVE au banc : le verre natif y est plus sombre qu'à l'écran de Damien) ;
//   langue : démarrage SANS langue imposée, comme `apps/desktop/run.sh` (`LANG=fr_FR.UTF-8`) : la langue du COMPTE
//            (Knaoxtest = `en` au serveur) doit l'emporter, comme CEF ;
//   anglais: l'accueil en anglais imposé (`TENTACLE_LANG=en`), sombre et clair.
//
//   node apps/desktop/recette/gpui/visuals.mjs [--only fiche,verre,langue,anglais] [--port 5918]
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { captureWindow } from "../lib/agent.mjs";
import { openApp } from "./app.mjs";

const arg = (name, fallback) => {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 ? process.argv[at + 1] : fallback;
};
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
const OUT = arg("out", `${process.env.HOME}/.cache/tentacle-coeur/reference/cef-0660079d1/anim/gpui-visuels`);
mkdirSync(OUT, { recursive: true });
const only = new Set(arg("only", "fiche,verre,langue,anglais").split(","));
const session = `${process.env.HOME}/.cache/tentacle-coeur/recette/v4/session-Knaoxtest.json`;
const port = Number(arg("port", "5918"));
const facts = {};

async function run(env, body) {
  const app = await openApp({ port, session, env });
  try {
    await app.ask({ op: "waitCalm", ms: 12000 });
    await wait(800);
    await body(app);
  } finally {
    await app.close();
  }
}

if (only.has("fiche")) {
  await run(["TENTACLE_THEME=dark", "TENTACLE_LANG=fr"], async (app) => {
    await app.ask({ op: "go", route: "/media/90d50b74d48412cfc9db9a256b1d0c64" });
    await app.ask({ op: "waitCalm", ms: 9000 });
    await wait(1500);
    captureWindow(app.pid, join(OUT, "fiche-metropolis.png"));
  });
}
if (only.has("verre")) {
  for (const theme of ["dark", "light"]) {
    for (const glass of ["on", "off"]) {
      await run([`TENTACLE_THEME=${theme}`, "TENTACLE_LANG=fr", ...(glass === "off" ? ["TENTACLE_LIQUID_GLASS=off"] : [])], async (app) => {
        await app.ask({ op: "click", find: "nav-customize" });
        await wait(900);
        captureWindow(app.pid, join(OUT, `colonne-${theme}-verre-${glass}.png`));
        await app.ask({ op: "key", key: "escape" });
        await wait(500);
        await app.ask({ op: "click", find: "nav-avatar" });
        await wait(900);
        captureWindow(app.pid, join(OUT, `compte-${theme}-verre-${glass}.png`));
      });
    }
  }
}
if (only.has("langue")) {
  // Aucun `TENTACLE_LANG` : la langue du système (fr) puis celle du compte, comme au lancement de Damien.
  await run(["LANG=fr_FR.UTF-8", "LC_ALL=fr_FR.UTF-8"], async (app) => {
    await wait(3000);
    facts.langue = (await app.ask({ op: "state" })).lang;
    captureWindow(app.pid, join(OUT, "langue-du-compte.png"));
  });
}
if (only.has("anglais")) {
  for (const theme of ["dark", "light"]) {
    await run([`TENTACLE_THEME=${theme}`, "TENTACLE_LANG=en"], async (app) => {
      captureWindow(app.pid, join(OUT, `accueil-en-${theme}.png`));
    });
  }
}
console.log(JSON.stringify(facts));
process.exit(0);
