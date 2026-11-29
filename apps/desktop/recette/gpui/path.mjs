#!/usr/bin/env node
// Le CHEMIN PRINCIPAL en variantes (session `recette`, quatrième tour) : accueil, fiche de Metropolis, lecteur du film,
// Réglages › Lecture — sombre / clair × français / anglais, verre coupé (la référence anglaise de CEF est sans verre).
// Capture SYSTÈME (la vidéo comprise), puis une planche par écran : CEF à gauche, GPUI à droite, une ligne par variante.
// Références : `reference/cef-0660079d1/<zone>/<écran>/<variante>/page.png` (français) et `…-en/…` (anglais).
//
//   node apps/desktop/recette/gpui/path.mjs [--head <sha>] [--screens accueil,fiche,lecteur,reglages] [--port 5918]
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { captureWindow } from "../lib/agent.mjs";
import { openApp } from "./app.mjs";

const arg = (name, fallback) => {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 ? process.argv[at + 1] : fallback;
};
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
const REF = `${process.env.HOME}/.cache/tentacle-coeur/reference`;
const head = arg("head", "?");
const OUT = join(REF, "cef-0660079d1", "anim", `gpui-${head}`, "chemin");
mkdirSync(OUT, { recursive: true });
const FONT = "/System/Library/Fonts/Supplemental/Arial.ttf";
const SCREENS = {
  accueil: { ref: "parcourir/accueil", route: "/" },
  fiche: { ref: "fiche/film", route: "/media/90d50b74d48412cfc9db9a256b1d0c64" },
  lecteur: { ref: "lecteur/film", route: "/watch/90d50b74d48412cfc9db9a256b1d0c64", player: true },
  reglages: { ref: "comptes/reglages-lecture", route: "/settings/playback" },
};
const VARIANTS = [["dark", "fr"], ["light", "fr"], ["dark", "en"], ["light", "en"]];
// Le lecteur en dernier : après lui, une page suivante ne se peignait pas toujours (vu au deuxième tour).
const screens = arg("screens", "accueil,fiche,reglages,lecteur").split(",");
const session = `${process.env.HOME}/.cache/tentacle-coeur/recette/v4/session-anim.json`; // aperçus coupés
const port = Number(arg("port", "5918"));

for (const [theme, lang] of VARIANTS) {
  const app = await openApp({ port, session, env: [`TENTACLE_THEME=${theme}`, `TENTACLE_LANG=${lang}`, "TENTACLE_LIQUID_GLASS=off"] });
  try {
    await app.ask({ op: "waitCalm", ms: 12000 });
    for (const name of screens) {
      const screen = SCREENS[name];
      await app.ask({ op: "go", route: screen.route });
      await app.ask({ op: "waitCalm", ms: 9000 });
      await wait(screen.player ? 4000 : 1500);
      if (screen.player) { await app.ask({ op: "pointer", x: 700, y: 500 }); await wait(150); await app.ask({ op: "pointer", x: 720, y: 520 }); await wait(700); }
      captureWindow(app.pid, join(OUT, `${name}-${theme}-${lang}.png`));
      if (screen.player) { await app.ask({ op: "key", key: "escape" }); await wait(1200); }
    }
  } finally {
    await app.close();
  }
}
for (const name of screens) {
  const tiles = [];
  for (const [theme, lang] of VARIANTS) {
    const variant = `${theme === "dark" ? "sombre" : "clair"}-sans-verre`;
    const ref = join(REF, lang === "en" ? "cef-0660079d1-en" : "cef-0660079d1", SCREENS[name].ref, variant, "page.png");
    const gpui = join(OUT, `${name}-${theme}-${lang}.png`);
    // La page de CEF peut être plus haute que la fenêtre : on n'en garde que le haut (1440 × 900 points).
    const refTop = join(OUT, `ref-${name}-${theme}-${lang}.png`);
    if (existsSync(ref)) spawnSync("magick", [ref, "-resize", "1440x", "-crop", "1440x900+0+0", "+repage", refTop]);
    const gpuiSmall = join(OUT, `small-${name}-${theme}-${lang}.png`);
    spawnSync("magick", [gpui, "-resize", "1440x", "-crop", "1440x900+0+0", "+repage", gpuiSmall]);
    tiles.push("-label", `CEF ${variant} ${lang}`, existsSync(refTop) ? refTop : "xc:gray", "-label", `GPUI ${variant} ${lang}`, gpuiSmall);
  }
  spawnSync("magick", ["montage", "-font", FONT, ...tiles, "-tile", "2x", "-geometry", "720x450+3+3", "-pointsize", "18", join(OUT, `planche-${name}.jpg`)]);
  console.log(join(OUT, `planche-${name}.jpg`));
}
process.exit(0);
