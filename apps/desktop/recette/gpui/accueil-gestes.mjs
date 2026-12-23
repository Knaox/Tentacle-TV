#!/usr/bin/env node
// Les gestes de l'ACCUEIL (D-51) : survol d'une vignette de « Là où vous en étiez », d'une affiche de « Derniers ajouts »,
// flèche d'une rangée, survol des ronds de la bannière — rejoués par les REPÈRES (`rail.*`, `card.*`, `scene.*`), en paire
// avec l'état de CEF. Session `recette`, vague 4E.
//
//   node apps/desktop/recette/gpui/accueil-gestes.mjs --mode serveur|direct --out <dossier jetable> [--theme sombre] [--port 5901]
import { execFileSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { openApp } from "./app.mjs";

const arg = (name, fallback) => {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 ? process.argv[at + 1] : fallback;
};
const REF = `${process.env.HOME}/.cache/tentacle-coeur/reference/cef-0660079d1/parcourir/accueil`;
const out = arg("out", "");
const mode = arg("mode", "serveur");
const theme = arg("theme", "sombre");
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
mkdirSync(join(out, "paires"), { recursive: true });
const session = `${process.env.HOME}/.cache/tentacle-coeur/recette/v4/session-${mode === "direct" ? "direct-" : ""}Knaoxtest.json`;
const app = await openApp({ port: Number(arg("port", "5901")), session, env: [`TENTACLE_THEME=${theme === "clair" ? "light" : "dark"}`, "TENTACLE_LANG=fr"] });

/** Les cartes posées DANS la rangée `rail` (repère `rail.<nom>`), de gauche à droite. */
async function cardsIn(rail) {
  const marks = (await app.ask({ op: "find", name: "" })).marks ?? [];
  const row = marks.find((m) => m.name === rail);
  if (!row) return [];
  return marks.filter((m) => m.name.startsWith("card.") && m.y >= row.y && m.y < row.y + row.height + 400).sort((a, b) => a.x - b.x);
}
async function shot(state) {
  const name = `${mode}.${theme}.accueil.${state}`;
  const png = join(out, `${name}.png`);
  await app.ask({ op: "shot", path: png });
  execFileSync("magick", [join(REF, `${theme}-sans-verre`, `etat-${state}.png`), "-resize", "720x", png, "-resize", "720x", "+append", "-quality", "82", join(out, "paires", `${name}.jpg`)]);
  console.log(name);
}
async function home(scroll) {
  await app.ask({ op: "key", key: "escape" });
  await app.ask({ op: "go", route: "/about" });
  await app.ask({ op: "waitCalm", ms: 6000 });
  await app.ask({ op: "go", route: "/" });
  await app.ask({ op: "waitCalm", ms: 10000 });
  await app.ask({ op: "pointer", x: 700, y: 120 });
  if (scroll) await app.ask({ op: "wheel", x: 700, y: 400, dy: -scroll });
  await sleep(900);
}
try {
  await app.ask({ op: "waitCalm", ms: 15000 });
  await home(560);
  const resume = await cardsIn("rail.resume");
  console.log(`« Là où vous en étiez » : ${resume.length} cartes`);
  if (resume[0]) {
    await app.ask({ op: "pointer", x: resume[0].x + resume[0].width / 2, y: resume[0].y + resume[0].height / 2 });
    await sleep(1100);
    await shot("survol-vignette");
  }
  await home(820);
  const marks = (await app.ask({ op: "find", name: "rail.library:" })).marks ?? [];
  const latest = marks.find((m) => !m.name.endsWith(".seeAll"));
  const added = latest ? await cardsIn(latest.name) : [];
  console.log(`première rangée de bibliothèque : ${latest?.name ?? "—"} (${added.length} cartes)`);
  if (added[1]) {
    await app.ask({ op: "pointer", x: added[1].x + added[1].width / 2, y: added[1].y + added[1].height / 2 });
    await sleep(1100);
    await shot("survol-affiche");
  }
  await home(0);
  const round = (await app.ask({ op: "find", name: "scene.watchlist" })).marks?.[0];
  if (round) {
    await app.ask({ op: "pointer", x: round.x + round.width / 2, y: round.y + round.height / 2 });
    await sleep(900);
    await shot("banniere-survol-rond");
  }
} finally {
  const fronts = await app.close();
  console.log(`premier plan : avant « ${fronts.before} », après « ${fronts.after} »`);
}
process.exit(0);
