#!/usr/bin/env node
// La garde « AUCUNE TRACE D'EXTENSION » (F-13, demande de Damien du 24/11) : le cœur Rust (`core/`) et le bureau
// (`apps/desktop/`) ne connaissent AUCUNE extension — ni son identifiant, ni son nom, ni une règle écrite pour elle, ni les
// services qu'elle pilote. Une extension se lit sur ce qu'elle DÉCLARE (`/api/plugins/active` : ses contrats, ses
// pages, ses mots) ; son nom vient de SON manifeste, à l'exécution. Ce fichier est le SEUL endroit qui les nomme.
//
//   node apps/desktop/tools/extension-traces-check.mjs          # sort en erreur à la première trace
//   node apps/desktop/tools/extension-traces-check.mjs --list   # le relevé complet, sans erreur (pour nettoyer)
//
// Ce qui est contrôlé : tout fichier TEXTE suivi par git sous `core/` et `apps/desktop/` — code, commentaires, scripts,
// documents. Ce qui ne l'est pas, et pourquoi (liste fermée, ci-dessous) :
//  - les DONNÉES DE RÉFÉRENCE (`core/parity/`, `core/contract/`) : des réponses de serveurs et des cas communs avec
//    le TypeScript, recopiés tels quels — on n'y réécrit pas ce qu'un vrai serveur a répondu ;
//  - les ESSAIS (fichiers d'essai, et tout ce qui suit `#[cfg(test)]` dans un fichier Rust) : ils éprouvent le
//    contrat générique avec des réponses réalistes ; aucun n'est compilé dans l'app ;
//  - les NOMS QUI TRAVERSENT (`WIRE`) : un champ d'une réponse du serveur, une clé i18n, une valeur d'énumération
//    du réseau — ils ne se renomment jamais (ils casseraient l'exécution, pas la compilation). Chaque entrée dit
//    d'où vient le nom ; une ligne n'est tolérée que si TOUTES ses traces sont de ces noms-là.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const SELF = "apps/desktop/tools/extension-traces-check.mjs";

// Les extensions connues et les services qu'elles pilotent. Une extension nouvelle s'ajoute ICI.
// Sensible à la casse, chaque forme écrite : « databaseErrorLogs » et « favoritesOnArrival » ne nomment personne.
const NAMES = ["vigie", "sillon", "seerr", "lidarr", "radarr", "sonarr", "prowlarr"];
const forms = (name) => `${name}|${name[0].toUpperCase()}${name.slice(1)}|${name.toUpperCase()}`;
const TRACE = new RegExp(`${NAMES.map(forms).join("|")}|\\b[Ss]eer\\b`, "g");

// Les noms qui traversent : le motif EXACT toléré, et sa source.
const WIRE = [
  { name: /\bvigieAvailable\b/, why: "champ de la réponse de `GET /api/preferences/reco` (serveur)" },
  { name: /\bincludeVigie\b/, why: "champ de `/api/preferences/reco` et clé i18n `settings.reco.includeVigie`" },
  { name: /\brecoVigie\b/, why: "identifiant d'un réglage du catalogue partagé (`wideSettingsSections.ts`) et ses clés i18n" },
  { name: /"vigieReco"/, why: "condition du catalogue des réglages partagé (clé du JSON recopié du TypeScript)" },
  { name: /["`]seerr["`]/, why: "valeur de `source` d'une bande-annonce (`/api/trailers`, serveur)" },
  { name: /\bjellyseerr\b/, why: "champ de `/api/trailers/readiness` et identifiant d'étape du guide partagé (`trailerGuide.ts`)" },
  { name: /\bstepJellyseerr(Title|Body)\b/, why: "clés i18n du guide des bandes-annonces (`trailerHelp`)" },
  { name: /\btrailersSeerr(On|Off)\b/, why: "clés i18n de l'administration (`adminJellyfin`)" },
  { name: /\brec_seer_[a-z_]+\b/, why: "clés i18n des extensions recommandées (`adminRecommended`)" },
  { name: /"redesignWiring\/vigie"/, why: "nom d'un dossier de l'app TV, lu sur le disque, dans ses plafonds (`core/tools/tv-ts-rules.json`)" },
];

// Hors contrôle : données de référence, essais, binaires.
const SKIPPED_DIRS = ["core/parity/", "core/contract/", "apps/desktop/recette/ref/",
  // Dépôt officiel : les traductions APLATIES du web que le kit embarque (données, `official-sync-paths.mjs`).
  "apps/desktop/crates/tentacle-gpui-kit/src/i18n/generated/"];
const TEST_FILE = /(^|\/)(tests?|testing)\/|_tests\/|(^|[_/])tests?(_[a-z_]+)?\.rs$|_tests\.rs$|test_kit\.rs$|\.test\.[a-z]+$|\.cases\.json$/;
const TEXT_FILE = /\.(rs|toml|md|mjs|js|ts|py|sh|json|txt|css|yml|yaml)$/;

function tracked() {
  const out = execFileSync("git", ["ls-files", "-z", "--", "core", "apps/desktop"], { cwd: root, maxBuffer: 64 << 20 });
  return out.toString("utf8").split("\0").filter(Boolean);
}

/** Les traces d'une ligne qui ne sont PAS couvertes par un nom qui traverse. */
function tracesOf(line) {
  let rest = line;
  for (const { name } of WIRE) rest = rest.replace(new RegExp(name.source, "g"), "");
  return rest.match(TRACE) ?? [];
}

const findings = [];
for (const file of tracked()) {
  if (file === SELF || !TEXT_FILE.test(file) || TEST_FILE.test(file)) continue;
  if (SKIPPED_DIRS.some((dir) => file.startsWith(dir))) continue;
  let text;
  try {
    text = readFileSync(resolve(root, file), "utf8");
  } catch {
    continue; // un fichier suivi mais absent du disque (lien, sous-module) : rien à lire
  }
  const lines = text.split("\n");
  for (let index = 0; index < lines.length; index += 1) {
    const line = lines[index];
    // Dans un fichier Rust, les essais vivent au pied du fichier : tout ce qui suit `#[cfg(test)]` en est.
    if (file.endsWith(".rs") && /^\s*#\[cfg\(test\)\]/.test(line)) break;
    const traces = tracesOf(line);
    if (traces.length > 0) {
      findings.push({ file, line: index + 1, traces: [...new Set(traces.map((t) => t.toLowerCase()))], text: line.trim() });
    }
  }
}

const list = process.argv.includes("--list");
if (findings.length === 0) {
  console.log("traces d'extension : aucune dans core/ ni apps/desktop/");
  process.exit(0);
}
const byFile = new Map();
for (const finding of findings) byFile.set(finding.file, [...(byFile.get(finding.file) ?? []), finding]);
for (const [file, found] of byFile) {
  console.error(`${file}`);
  for (const { line, traces, text } of found) console.error(`  ${line}: [${traces.join(", ")}] ${text.slice(0, 150)}`);
}
console.error(`\n${findings.length} trace(s) d'extension dans ${byFile.size} fichier(s).`);
console.error("Le cœur et le bureau ne nomment aucune extension : une fonction se lit sur le CONTRAT déclaré, un nom vient du manifeste.");
console.error("Un nom qui traverse (champ du serveur, clé i18n) s'ajoute à WIRE avec sa source — jamais une trace de code ou de commentaire.");
process.exit(list ? 0 : 1);
