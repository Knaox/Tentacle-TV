#!/usr/bin/env node
// D-9 : le HORS LIGNE d'un film de bout en bout (Knaoxtest, mode serveur, profil JETABLE : rien ne reste sur le Mac).
// Fiche de « Charge » → bouton « garder hors ligne » (`detail.offline`) → la feuille → son bouton principal → le
// transfert → `/downloads` (la ligne, son état) → la fiche (son marqueur gardé) → la lecture du titre gardé.
// En deux temps : sans `--at`, la feuille est seulement capturée (pour y lire la place du bouton) ; avec
// `--at x,y`, le parcours entier. Chaque étape est une capture SYSTÈME.
//
//   node apps/desktop/recette/gpui/offline.mjs [--at 720,610] [--port 5917]
import { mkdirSync } from "node:fs";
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
const OUT = arg("out", `${process.env.HOME}/.cache/tentacle-coeur/reference/cef-0660079d1/anim/gpui-hors-ligne`);
mkdirSync(OUT, { recursive: true });
const ids = await resolveIds(await bancSession("Knaoxtest"));
if (!ids.filmCharge) throw new Error("« Charge » introuvable au banc");
const at = arg("at", null)?.split(",").map(Number);
const facts = { steps: [] };
const app = await openApp({ port: Number(arg("port", "5917")), session: `${process.env.HOME}/.cache/tentacle-coeur/recette/v4/session-anim.json`, env: ["TENTACLE_THEME=dark", "TENTACLE_LANG=fr", "TENTACLE_LIQUID_GLASS=off"] });
const step = async (name) => { captureWindow(app.pid, join(OUT, `${name}.png`)); facts.steps.push({ name, route: (await app.ask({ op: "state" })).route }); };
try {
  await app.ask({ op: "waitCalm", ms: 12000 });
  await app.ask({ op: "go", route: `/media/${ids.filmCharge}` });
  await app.ask({ op: "waitCalm", ms: 9000 });
  await wait(1200);
  await step("1-fiche");
  facts.offlineButton = (await app.ask({ op: "click", find: "detail.offline" })).ok ?? false;
  await wait(1000);
  await step("2-feuille");
  if (at) {
    await app.ask({ op: "click", x: at[0], y: at[1] });
    await wait(1500);
    await step("3-apres-clic");
    // Le transfert (14 Mio au banc) : on laisse le pilote travailler.
    await wait(12000);
    await app.ask({ op: "go", route: "/downloads" });
    await app.ask({ op: "waitCalm", ms: 9000 });
    await wait(1000);
    await step("4-transferts");
    facts.rows = ((await app.ask({ op: "find", name: "offline." })).marks ?? []).map((m) => m.name);
    await app.ask({ op: "go", route: `/media/${ids.filmCharge}` });
    await app.ask({ op: "waitCalm", ms: 9000 });
    await wait(1200);
    await step("5-fiche-gardee");
    await app.ask({ op: "click", find: "detail.play" });
    await wait(5000);
    await step("6-lecture");
  }
} finally {
  await app.close();
}
console.log(JSON.stringify(facts, null, 1));
process.exit(0);
