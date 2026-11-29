#!/usr/bin/env node
// L'INDEX des animations de la référence (`anim/INDEX.md`) : une ligne par scène — ce qu'elle montre, ses variantes
// filmées (nombre d'images), ses repères. Relancé à la main après une passe de `motion.mjs`.
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { SCENES } from "./motion-catalog.mjs";

const OUT = `${process.env.HOME}/.cache/tentacle-coeur/reference/cef-0660079d1/anim`;
const rows = [];
for (const scene of SCENES) {
  const dir = join(OUT, scene.id);
  if (!existsSync(dir)) { rows.push(`| \`${scene.id}\` | ${scene.title} | — pas encore filmée | |`); continue; }
  const variants = readdirSync(dir).filter((v) => existsSync(join(dir, v, "trace.json")));
  const cells = variants.map((v) => {
    const t = JSON.parse(readFileSync(join(dir, v, "trace.json"), "utf8"));
    const marks = Object.entries(t.marks ?? {}).map(([k, x]) => `${k} ${x}`).join(", ");
    return `${v} (${t.frames.length} img${marks ? ` ; ${marks}` : ""})`;
  });
  rows.push(`| \`${scene.id}\` | ${scene.title} | ${cells.join("<br>") || "—"} | \`anim/${scene.id}/<variante>/planche.jpg\` |`);
}
writeFileSync(join(OUT, "INDEX.md"), `# Les ANIMATIONS de la référence CEF — index (\`desktop/recette/ref/anim-index.mjs\`, ${new Date().toISOString().slice(0, 16)})

Une scène = un geste joué par de vrais évènements d'entrée, puis le FILM de la page (\`f+NNNN.jpg\` : ms après le geste vu
par la page, une image par image composée), la \`planche.jpg\` (12 images réparties, recadrées sur les sondes), la
\`trace.json\` (image par image : cadre, opacité, transformation, filtre des sondes ; repères ; requêtes relevées).
Pour juger GPUI : la même scène, la même variante, image contre image et courbe contre courbe. Les instants
\`vu-*\` : distance de chaque image à l'image finale (voir \`refonte/vague4b/recette/mesures-cef.md\`).
MAQUETTES (dites dans le titre) : \`REF_RECO_SPOTLIGHT=1\` (bannière de « Pour vous »), \`REF_MANY_SEASONS=1\` (24 saisons).

| Scène | Ce qu'elle montre | Variantes filmées | Planche |
|---|---|---|---|
${rows.join("\n")}
`);
console.log(`${rows.length} scènes → ${join(OUT, "INDEX.md")}`);
