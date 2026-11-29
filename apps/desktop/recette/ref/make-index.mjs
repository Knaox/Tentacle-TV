#!/usr/bin/env node
// L'INDEX de la référence (session `recette`, vague 4) : route → fichiers, zone, session propriétaire, ce qui
// manque et pourquoi. Relit les `meta.json` écrits par `run.mjs` ; se rejoue après chaque lot.
//
//   node desktop/recette/ref/make-index.mjs [--out <référence>]
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const arg = (name, fallback) => {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 ? process.argv[at + 1] : fallback;
};
const OUT = arg("out", `${process.env.HOME}/.cache/tentacle-coeur/reference/cef-0660079d1`);
const VARIANTS = ["sombre-sans-verre", "clair-sans-verre", "sombre-verre", "clair-verre"];
const ZONES = [["coquille", "socle"], ["comptes", "comptes"], ["parcourir", "parcourir"], ["fiche", "fiche"], ["lecteur", "lecteur"],
  ["ensemble", "ensemble"], ["octave", "octave"]];
const missingFile = join(OUT, "MANQUES.md");

const rows = [];
let total = 0;
let done = 0;
const lines = [];
for (const [zone, owner] of ZONES) {
  const dir = join(OUT, zone);
  if (!existsSync(dir)) continue;
  const routes = readdirSync(dir).filter((d) => existsSync(join(dir, d, "meta.json"))).map((d) => JSON.parse(readFileSync(join(dir, d, "meta.json"), "utf8")))
    .sort((a, b) => String(a.id).localeCompare(String(b.id)));
  lines.push(`\n## Zone \`${zone}/\` — session propriétaire : \`${owner}\` (${routes.length} routes)\n`,
    "| Route (dossier) | Adresse | Ce que c'est | Variantes | États (fichiers `etat-<nom>.*`) | À savoir |", "|---|---|---|---|---|---|");
  for (const meta of routes) {
    total++;
    if (meta.missing) {
      lines.push(`| \`${zone}/${meta.id}/\` | — | ${meta.title ?? ""} | **MANQUE** | — | ${meta.missing} |`);
      continue;
    }
    const have = VARIANTS.filter((v) => meta.variants?.[v]);
    if (have.length === VARIANTS.length) done++;
    const states = Object.entries(meta.states ?? {}).map(([name, s]) => {
      const bad = VARIANTS.filter((v) => s[v] && s[v] !== "ok");
      return `\`${name}\`${bad.length ? ` (manqué : ${bad.join(", ")})` : ""}`;
    });
    const owned = meta.owner && meta.owner !== owner ? ` (à \`${meta.owner}\`)` : "";
    const notes = [meta.notes, meta.shortcuts ? `Raccourcis : ${meta.shortcuts.join(" ; ")}` : null, meta.account && meta.account !== "Knaoxtest" ? `compte : ${meta.account}` : null].filter(Boolean).join(" ");
    lines.push(`| \`${zone}/${meta.id}/\`${owned} | \`${meta.path}\` | ${meta.title ?? ""} | ${have.length === 4 ? "les 4" : have.join(", ") || "aucune"} | ${states.join(", ") || "—"} | ${notes} |`);
    rows.push(meta);
  }
}
const size = (() => {
  let bytes = 0;
  const walk = (d) => { for (const n of readdirSync(d)) { const p = join(d, n); const s = statSync(p); if (s.isDirectory()) walk(p); else bytes += s.size; } };
  walk(OUT);
  return `${(bytes / 1e9).toFixed(2)} Go`;
})();
const head = `# Référence CEF \`0660079d1\` — INDEX (session \`recette\`, vague 4)

Tenu à jour par \`desktop/recette/ref/make-index.mjs\` — ${new Date().toLocaleString("fr-FR")} — **${done} routes complètes (4 variantes) sur ${total} au catalogue**, ${size}.
Source : l'app CEF FIGÉE (\`~/.cache/tentacle-cef/build/perf-dist/Tentacle.app\`, web \`perf/web-cef-dist\`), fenêtre 1440 × 900 à l'échelle 2
(captures 2880 × 1800), contre le banc (\`127.0.0.1:13001\`), français. **Lecture seule** : n'écris rien ici (propriétaire : \`recette\`).

## Comment la lire

Un dossier par route : \`<zone>/<route>/\`.

| Fichier | Ce qu'il porte |
|---|---|
| \`<variante>/page.png\` | la capture de la FENÊTRE (feux et bande de titre natifs compris), haut de page. Variantes : \`sombre-sans-verre\`, \`clair-sans-verre\` (verre coupé, \`TENTACLE_LIQUID_GLASS=off\` : le rendu « d'avant »), \`sombre-verre\`, \`clair-verre\` (Liquid Glass allumé, défaut de la 1.50) |
| \`<variante>/page.y00800.png\`… | les TRANCHES d'une page plus haute que la fenêtre (défilée de 800 pt en 800 pt) |
| \`<variante>/page.txt\` | **le relevé du DOM à lire et à \`grep\`** : une ligne par nœud — \`balise.classes [x,y largeur×hauteur] "texte" attributs\` puis ses styles calculés \`{ … }\` (seulement ce qui s'écarte de la valeur initiale ou, pour une propriété héritée, du parent), ses \`::before\` / \`::after\`, le dessin d'une icône (\`svg:\`). Cadres en POINTS, origine en haut à gauche de la page. Abréviations : \`bg\`, \`size\`, \`weight\`, \`lh\` (interligne), \`ls\` (interlettrage), \`radius\`, \`shadow\`, \`tr-prop / tr-dur / tr-ease / tr-delay\` (transition), \`anim / anim-dur / anim-ease / anim-iter\` (animation, à croiser avec \`global/keyframes.css\`) |
| \`<variante>/page.dom.json\` | le même relevé en arbre JSON (\`t\` balise, \`c\` classes, \`r\` cadre, \`x\` texte, \`a\` attributs, \`s\` styles, \`k\` enfants) + \`meta\` (adresse, taille de page, animations EN COURS avec durée et courbe) + \`controls\` |
| \`<variante>/page-entiere.txt\` / \`.dom.json\` | le relevé de la page ENTIÈRE après défilement (rangées paresseuses montées) |
| \`<variante>/etat-<nom>.png\` / \`.txt\` / \`.dom.json\` | un ÉTAT : survol, menu ouvert, modale, défilement… (le pointeur y est où le geste l'a laissé) |
| \`<variante>/etat-<nom>.t120.png\`… | une ANIMATION : la même scène à plusieurs instants (ms après le geste) |
| \`controles.md\`, \`controles-etat-<nom>.md\` | l'inventaire : boutons, liens, champs, rôles, **infobulles** (\`title\` = bulle native au survol ; \`aria-label\`), titres — avec leurs cadres |
| \`meta.json\` | adresse, compte, variantes prises, états (ok / manqué), notes |

Globaux (\`global/\`) : \`jetons.<variante>.json\` (toutes les variables CSS \`--*\` CALCULÉES de \`:root\`, polices chargées),
\`keyframes.css\` (les \`@keyframes\` de la feuille livrée), \`mouvements-framer.md\` (entrées, sorties, ressorts lus dans le code),
\`RACCOURCIS.md\` (tous les gestionnaires de touches, et l'essentiel en tableau).

À savoir :
- **Le verre** : fenêtre de banc en ARRIÈRE-PLAN, donc verre natif vu INACTIF (plus sombre qu'actif) ; la lentille de la page, elle, est fidèle.
- **Les infobulles natives** (\`title\`) ne se dessinent pas dans une capture : elles sont dans \`controles.md\`.
- **Mode direct (Jellyfin sans serveur)** : la référence CEF n'en a PAS — une adresse de Jellyfin y est refusée (\`comptes/bienvenue/…/etat-erreur-jellyfin\`). Le mode direct du bureau GPUI se juge sur les mêmes écrans, moins ce que Jellyfin seul ne sait pas faire.
- La bannière de l'accueil tourne et zoome : deux captures de la même page n'ont pas le même titre à la une.
- Le banc n'a ni clé TMDB ni extension active (Vigie, Sillon) : voir « Ce qui manque ».
`;
const missing = existsSync(missingFile) ? `\n${readFileSync(missingFile, "utf8")}` : "";
writeFileSync(join(OUT, "INDEX.md"), `${head}${lines.join("\n")}\n${missing}`);
console.log(`INDEX : ${done} routes complètes sur ${total} (${size})`);
