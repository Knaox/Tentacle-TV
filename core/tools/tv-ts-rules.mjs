#!/usr/bin/env node
// CE QUE LA TV (Apple TV, Android TV) LIT ENCORE DES RÈGLES TYPESCRIPT, dossier par dossier. Comment cela se compte :
// `ts-rules.mjs`, commun au mobile. But : zéro, comme lui (au départ, 31/12/2026 : 241 fichiers dans l’app, 38 dans `tv-core`).
//
//   node core/tools/tv-ts-rules.mjs            # le relevé, et la garde (échoue si un dossier monte)
//   node core/tools/tv-ts-rules.mjs --write    # abaisse les plafonds à ce qui reste (refuse d'en monter un)
//   node core/tools/tv-ts-rules.mjs --files redesignWiring/home   # les fichiers d'un dossier, et ce qu'ils prennent
//   node core/tools/tv-ts-rules.mjs --write --raise          # monte un plafond : à dire dans le message du commit
//
// ⚠️ Ce que cette garde NE VOIT PAS : une règle de métier écrite dans `apps/tv`, dans `tv-core` (`session`, `player`, `titles`,
// `cards`…), en Swift ou en Kotlin. Elle ne lit que les imports. Restent hors du moteur, exprès, la télécommande, le focus et
// le dessin (`tv-core` : `focus`, `nav`, `remote`, `input`, `panels`, `render`).
import { runAsCommand } from "./ts-rules.mjs";

/**
 * CE QUI RESTE EN TYPESCRIPT, EXPRÈS : chaque nom, et pourquoi le moteur ne le porte pas. Vide au départ. Un nom de plus ici est une
 * décision : sa raison s'écrit avec lui, et « c'était plus vite fait » n'en est pas une. Celles du mobile
 * (`mobile-ts-rules.mjs`) sont de bons exemples : du dessin, ou ce qui se décide avant que le moteur soit là.
 */
const exempt = [];

/** @type {import("./ts-rules.mjs").Profile} */
export const TV = {
  app: "de la TV",
  command: "tv-ts-rules.mjs",
  ceilings: "tv-ts-rules.json",
  sources: [{ dir: "apps/tv/src", as: "" }, { dir: "packages/tv-core/src", as: "tv-core" }],
  exempt,
};

runAsCommand(TV, import.meta.url);
