// Extrait des icônes Phosphor du web (`@phosphor-icons/react`, cadre 256) en
// SVG, pour `assets/icons/` — chaque fichier devient une variante de `shell::Icon`.
// Les graisses du web : regular, fill, bold (`apps/web/tooling/phosphorWeights.ts`).
//
//   node tools/phosphor_icons.mjs <node_modules>/@phosphor-icons/react/dist/defs \
//        assets/icons Heart:regular Heart:fill CaretLeft:bold
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [defs, out, ...specs] = process.argv.slice(2);
for (const spec of specs) {
  const [name, weight = "regular"] = spec.split(":");
  const source = readFileSync(join(defs, `${name}.es.js`), "utf8");
  const start = source.indexOf(`"${weight}",`);
  if (start < 0) throw new Error(`${name} : graisse ${weight} introuvable`);
  const end = source.indexOf("]", start);
  const paths = [...source.slice(start, end).matchAll(/d: "([^"]+)"/g)].map((m) => m[1]);
  if (paths.length === 0) throw new Error(`${name}:${weight} : aucun tracé`);
  const file = `${name.replace(/([a-z0-9])([A-Z])/g, "$1_$2").toLowerCase()}-${weight}.svg`;
  const body = paths.map((d) => `<path d="${d}"/>`).join("");
  writeFileSync(join(out, file), `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">${body}</svg>\n`);
  console.log(file);
}
