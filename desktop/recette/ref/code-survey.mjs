#!/usr/bin/env node
// Ce qui se LIT dans le code de la référence (ancien web, commit 0660079d1) et ne se voit pas sur une capture :
// les RACCOURCIS clavier (gestionnaires de touches) et les MOUVEMENTS de framer-motion (`initial`, `animate`,
// `exit`, `transition`, `whileHover`…). Écrit `global/RACCOURCIS.md` et `global/mouvements-framer.md`.
//
//   node desktop/recette/ref/code-survey.mjs [--out <référence>] [--src ~/.cache/tentacle-coeur/perf/old-web-src]
import { mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";

const arg = (name, fallback) => {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 ? process.argv[at + 1] : fallback;
};
const OUT = join(arg("out", `${process.env.HOME}/.cache/tentacle-coeur/reference/cef-0660079d1`), "global");
const SRC = join(arg("src", `${process.env.HOME}/.cache/tentacle-coeur/perf/old-web-src`), "apps/web/src");
const SKIP = /(\.test\.|\/dev\/|\/mirror\/|setupWizard|\/whatsNew\/scenes\/)/;

function* files(dir) {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) yield* files(path);
    else if (/\.(ts|tsx)$/.test(name) && !SKIP.test(path)) yield path;
  }
}

const KEY = /(\bkey === "|\.key === |\.code === |\.key\.toLowerCase\(\)|switch \((e|event)\.(key|code)\)|case "(Arrow|Escape|Enter| |Key|Space|Tab|Home|End|Page)|metaKey|ctrlKey|aria-keyshortcuts|accessKey)/;
const MOTION = /\b(initial|animate|exit|transition|whileHover|whileTap|whileFocus|variants|layoutId|layout)=\{|\b(spring|duration|ease|stiffness|damping|delay|staggerChildren): /;
const keys = [];
const motion = [];
for (const file of files(SRC)) {
  const rel = relative(SRC, file);
  const lines = readFileSync(file, "utf8").split("\n");
  const usesMotion = lines.some((l) => /framer-motion|from "motion/.test(l));
  const k = [];
  const m = [];
  lines.forEach((line, i) => {
    if (KEY.test(line)) k.push(`  ${String(i + 1).padStart(4)}: ${line.trim().slice(0, 200)}`);
    if (usesMotion && MOTION.test(line)) m.push(`  ${String(i + 1).padStart(4)}: ${line.trim().slice(0, 220)}`);
  });
  if (k.length) keys.push([rel, k]);
  if (m.length) motion.push([rel, m]);
}
mkdirSync(OUT, { recursive: true });
const head = `# Raccourcis clavier de la référence (lus dans le code, commit 0660079d1)

Source : \`~/.cache/tentacle-coeur/perf/old-web-src/apps/web/src\` (= \`Tentacle-TV/apps/web/src\` au même commit).

## L'essentiel

| Où | Touche | Effet | Source |
|---|---|---|---|
| Partout (hors lecteur, hors Octave, hors ligne) | ⌘K (Ctrl+K), « / » (hors d'un champ) | ouvre la palette de recherche | \`components/search/omniboxStore.ts\` |
| Palette | ↑ ↓ | parcourir ; Entrée : ouvrir ; Tab ou → : compléter ; ⌘Entrée (ou Entrée sans résultat choisi) : tous les résultats (\`/search?q=\`) ; Échap : fermer | \`components/search/omnibox/Omnibox.tsx\` |
| Lecteur (bureau, mpv) | Espace | lecture / pause | \`hooks/useDesktopPlayerShortcuts.ts\` |
| Lecteur (bureau) | ← / → | −10 s / +30 s | idem |
| Lecteur (bureau) | F | plein écran | idem |
| Lecteur (bureau) | N / P | épisode suivant / précédent (s'il existe) | idem |
| Lecteur (bureau) | I | réduire en incrustation (PiP) | idem |
| Lecteur (bureau) | Échap | quitte le plein écran, sinon quitte la lecture (un panneau ouvert se ferme d'abord par sa propre écoute) | idem |
| Lecteur (web, \`<video>\`) | Espace, F, Échap, ← →, ↑ ↓ (volume ±10 %), M (muet), N, P, S (sous-titres), C (piste de sous-titres suivante), R (reprendre à 0) | — | \`hooks/usePlayerHotkeys.ts\` |
| Lecteur de bande-annonce | voir \`components/trailerPlayer/trailerPlayerKeys.ts\` | — | — |
| Modales, feuilles, menus | Échap : fermer ; Tab : piège de focus | — | \`components/ui/Modal.tsx\`, \`Sheet.tsx\` |
| Onglets (\`role=tab\`) | ← → Home End | onglet voisin / premier / dernier | \`components/ui/tabsKeyboard.ts\` |
| Menu du compte, menu « Plus » | ↑ ↓ Home End Échap | — | \`components/userMenu/useMenuKeyboard.ts\`, \`PlusMenu.tsx\` |
| Rangées de cartes | ← → au focus | carte voisine | \`components/rows/MediaRow.tsx\`, \`HorizontalScrollRow.tsx\` |
| Nouveautés | ← → : nouveauté précédente / suivante ; Échap : fermer | — | \`whatsNew/useWhatsNewKeys.ts\` |
| Affiner | ← pas pour moi · → j'aime · ↑ coup de cœur · ↓ passer · ⌘Z annuler · Espace synopsis | (dit au pied de la page) | \`components/swipe/useSwipeKeyboard.ts\` |
| « Qui regarde ? », galerie des photos | flèches : profil / personnage voisin ; Entrée : choisir | — | \`profiles/picker/rowKeys.ts\`, \`profiles/avatarGallery/gridKeys.ts\` |

Chaque ligne « L'essentiel » se vérifie ci-dessous, fichier par fichier (numéro de ligne : code).

## Tous les gestionnaires de touches (${keys.length} fichiers)
`;
writeFileSync(join(OUT, "RACCOURCIS.md"), head + keys.map(([rel, k]) => `\n### ${rel}\n\n\`\`\`\n${k.join("\n")}\n\`\`\`\n`).join(""));
writeFileSync(join(OUT, "mouvements-framer.md"), `# Mouvements framer-motion de la référence (lus dans le code, commit 0660079d1)

Les animations CSS sont dans \`keyframes.css\` et dans les relevés (\`anim\`, \`tr-*\`). Ici : ce que framer-motion anime
(entrées, sorties, ressorts, durées), fichier par fichier — numéro de ligne : code. ${motion.length} fichiers.
${motion.map(([rel, m]) => `\n### ${rel}\n\n\`\`\`\n${m.join("\n")}\n\`\`\`\n`).join("")}`);
console.log(`raccourcis : ${keys.length} fichiers ; mouvements : ${motion.length} fichiers → ${OUT}`);
