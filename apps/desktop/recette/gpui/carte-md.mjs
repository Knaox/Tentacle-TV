#!/usr/bin/env node
// Le tableau d'ensemble de la carte (D-51) : route × mode × thème → état, à partir des résultats de `carte.mjs`
// (`carte.<mode>.<compte>.json`) et des VERDICTS posés à l'œil par `recette` (un JSON : { "<zone>/<route>|<mode>|<thème>":
// "ok" | "REC-n, REC-m" | "absent attendu" | … }). Une case sans verdict dit seulement ce que la machine a vu.
//
//   node apps/desktop/recette/gpui/carte-md.mjs --results <dossier>[,<dossier>…] --verdicts <verdicts.json> --out carte.md
import { existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { LOTS } from "../ref/catalog/index.mjs";

const arg = (name, fallback) => {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 ? process.argv[at + 1] : fallback;
};
const dirs = arg("results", "").split(",").filter(Boolean);
const verdicts = existsSync(arg("verdicts", "")) ? JSON.parse(readFileSync(arg("verdicts"), "utf8")) : {};
const COLUMNS = [["serveur", "sombre"], ["serveur", "clair"], ["direct", "sombre"], ["direct", "clair"]];

const seen = new Map();
for (const dir of dirs) {
  for (const file of readdirSync(dir).filter((name) => /^carte\..+\.json$/.test(name))) {
    for (const row of JSON.parse(readFileSync(join(dir, file), "utf8"))) seen.set(`${row.id}|${row.mode}|${row.theme}`, row);
  }
}

/** Ce que dit une case : le verdict s'il existe, sinon le constat de la machine. */
function cell(id, mode, theme) {
  const key = `${id}|${mode}|${theme}`;
  if (verdicts[key]) return verdicts[key];
  const row = seen.get(key);
  if (!row) return "·";
  if (!row.shot) return row.note ?? "?";
  return `vu${row.calm ? "" : ", pas calme"} (${row.share ?? "—"} %)`;
}

const lines = ["| Zone | Route | Adresse | Serveur · sombre | Serveur · clair | Direct · sombre | Direct · clair |", "|---|---|---|---|---|---|---|"];
const done = new Set();
for (const routes of Object.values(LOTS)) {
  for (const route of routes) {
    const id = `${route.zone}/${route.id}`;
    if (done.has(id)) continue;
    done.add(id);
    const path = typeof route.path === "function" ? "(banc)" : route.path;
    lines.push(`| ${route.zone} | ${route.id} | \`${path}\` | ${COLUMNS.map(([m, t]) => cell(id, m, t)).join(" | ")} |`);
  }
}
writeFileSync(arg("out", "carte.md"), `${lines.join("\n")}\n`);
console.log(`${done.size} routes`);
