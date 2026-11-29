// Fabrique `table.rs` : les poids de tri du répertoire latin, RELEVÉS sur le
// collateur d'ICU (celui de `String.prototype.localeCompare`, règles racine de
// CLDR — celles de l'anglais et du français).
//
//   node core/crates/tentacle-core/src/offline/rules/js_collate/generate.mjs
//
// Rien n'est recopié d'une table Unicode : chaque poids est déduit de
// comparaisons faites par ICU, à trois forces (lettre, accent, casse).
import { writeFileSync } from "node:fs";

const P = new Intl.Collator("und", { sensitivity: "base" });
const S = new Intl.Collator("und", { sensitivity: "accent" });
const T = new Intl.Collator("und", { sensitivity: "variant" });

const RANGES = [[0x09, 0x0d], [0x20, 0x7e], [0xa0, 0x17f], [0x2b0, 0x2ff], [0x1e00, 0x1eff], [0x2010, 0x2027], [0x2030, 0x205e], [0x20a0, 0x20bf], [0x2122, 0x2122]];
const chars = [];
for (const [from, to] of RANGES) for (let cp = from; cp <= to; cp += 1) chars.push(String.fromCodePoint(cp));
const hex = (text) => [...text].map((c) => c.codePointAt(0).toString(16)).join("+");

// Les accents : leur ordre est le même sous toutes les lettres.
const allMarks = [];
for (let cp = 0x300; cp <= 0x36f; cp += 1) allMarks.push(String.fromCodePoint(cp));
const marks = allMarks.filter((m) => S.compare(`a${m}`, "a") !== 0).sort((x, y) => S.compare(`a${x}`, `a${y}`));
const markWeight = new Map();
let weight = 0;
marks.forEach((m, i) => {
  if (i === 0 || S.compare(`a${marks[i - 1]}`, `a${m}`) !== 0) weight += 1000;
  markWeight.set(m, weight);
});
const distinctMarks = marks.filter((m, i) => i === 0 || markWeight.get(m) !== markWeight.get(marks[i - 1]));
/** Le poids d'un pseudo-accent : entre les accents qui rangent `plain(mark)` avant et après `target`. */
const pseudoWeight = (plain, target) => distinctMarks.filter((m) => S.compare(plain(m), target) < 0).length * 1000 + 500;

const ignorable = [];
const decomposed = [];
const atomic = [];
for (const ch of chars) {
  const nfd = ch.normalize("NFD");
  if (P.compare(ch, "") === 0) ignorable.push(ch);
  else if (nfd !== ch) decomposed.push([ch, nfd]);
  else atomic.push(ch);
}

const known = new Set(chars);
atomic.sort(P.compare);
const classes = [];
for (const ch of atomic) {
  const last = classes[classes.length - 1];
  if (last !== undefined && P.compare(last[0], ch) === 0) last.push(ch);
  else classes.push([ch]);
}

const ALNUM = "abcdefghijklmnopqrstuvwxyz0123456789";
const isUpper = (ch) => ch.toLowerCase() !== ch;
const simple = []; // [ch, rang primaire, rang tertiaire]
const variants = []; // [ch, lettre de base, poids du pseudo-accent]
const expansions = []; // [ch, lettres, poids du pseudo-accent après la première]
let rank = 0;
let digitRank = 0;
for (const members of classes) {
  const ascii = members.filter((ch) => ch.length === 1 && ch.charCodeAt(0) < 0x7f);
  // Une ligature vaut plusieurs lettres : sa décomposition de compatibilité (« … » = « ... »),
  // sinon deux lettres ou chiffres ASCII (« æ » = « ae »).
  const lettersOf = (ch) => {
    const spelled = ch.normalize("NFKD");
    if (spelled.length > 1 && [...spelled].every((c) => known.has(c)) && P.compare(ch, spelled) === 0) return spelled;
    for (const x of ALNUM) for (const y of ALNUM) if (P.compare(ch, x + y) === 0) return isUpper(ch) ? (x + y).toUpperCase() : x + y;
    return null;
  };
  if (ascii.length === 0 && lettersOf(members[0]) !== null) {
    for (const ch of members) {
      const letters = lettersOf(ch) ?? lettersOf(members[0]);
      // Même accent que ses lettres : seule la casse (rang tertiaire) les sépare.
      const plainAccent = S.compare(letters, ch) === 0;
      const weight = plainAccent ? 0 : pseudoWeight((m) => letters[0] + m + letters.slice(1), ch);
      expansions.push([ch, letters, weight, plainAccent && T.compare(letters, ch) !== 0 ? 5 : 0]);
    }
    continue;
  }
  rank += 1;
  if (members.includes("0")) digitRank = rank;
  const bySecondary = [...members].sort(S.compare);
  const plain = bySecondary.filter((ch) => S.compare(ch, bySecondary[0]) === 0).sort(T.compare);
  let tertiary = -1;
  plain.forEach((ch, i) => {
    if (i === 0 || T.compare(plain[i - 1], ch) !== 0) tertiary += 1;
    simple.push([ch, rank, tertiary]);
  });
  // Les autres membres : la lettre de base (de même casse) suivie d'un pseudo-accent. Deux
  // variantes de même place parmi les accents se départagent entre elles (poids, puis rang tertiaire).
  const others = bySecondary.filter((c) => !plain.includes(c)).map((ch) => {
    const base = plain.find((b) => isUpper(b) === isUpper(ch) && /[A-Za-z]/.test(b)) ?? plain[0];
    return { ch, base, weight: pseudoWeight((m) => base + m, ch), tertiary: 0 };
  });
  others.sort((x, y) => x.weight - y.weight || T.compare(x.ch, y.ch));
  others.forEach((row, i) => {
    const before = others[i - 1];
    if (before === undefined || Math.floor(before.weight / 1000) !== Math.floor(row.weight / 1000)) return;
    const lowered = (text) => text.toLowerCase();
    if (S.compare(lowered(before.ch), lowered(row.ch)) !== 0 && S.compare(before.ch, row.ch) !== 0) row.weight = before.weight + 1;
    else {
      row.weight = before.weight;
      row.tertiary = T.compare(before.ch, row.ch) === 0 || before.base !== row.base ? before.tertiary : before.tertiary + 1;
    }
  });
  for (const row of others) variants.push([row.ch, row.base, row.weight, row.tertiary]);
}

const pack = (rows, write) => {
  const lines = [];
  let line = "";
  for (const row of rows) {
    const cell = write(row);
    if (line.length + cell.length + 1 > 100) {
      lines.push(line);
      line = "";
    }
    line += (line === "" ? "" : " ") + cell;
  }
  if (line !== "") lines.push(line);
  return lines.map((text) => `    ${text}\\n\\`).join("\n");
};
const table = (name, doc, rows, write) => `/// ${doc}\npub(super) const ${name}: &str = "\\\n${pack(rows, write)}\n";\n`;

const out = `//! Les poids de tri du répertoire latin — FICHIER DÉRIVÉ, jamais retouché :
//! \`node …/js_collate/generate.mjs\` le réécrit d'après le collateur d'ICU.
//! Les points de code sont en hexadécimal, les champs séparés par « : ».

/// Le rang primaire du chiffre « 0 » : en dessous, blancs, ponctuation et symboles.
pub(super) const DIGIT_RANK: u32 = ${digitRank};

${table("SIMPLE", "Un caractère d'un seul poids : `point:rang primaire:rang tertiaire`.", simple, ([ch, r, t]) => `${hex(ch)}:${r}:${t}`)}
${table("VARIANTS", "Une lettre barrée ou crochetée : `point:lettre de base:poids du pseudo-accent:son rang tertiaire`.", variants, ([ch, base, w, t]) => `${hex(ch)}:${hex(base)}:${w}:${t}`)}
${table("EXPANSIONS", "Une ligature : `point:lettres:poids du pseudo-accent posé après la première:rang tertiaire ajouté`.", expansions, ([ch, letters, w, t]) => `${hex(ch)}:${hex(letters)}:${w}:${t}`)}
${table("MARKS", "Un accent combinant : `point:poids secondaire`.", marks, (m) => `${hex(m)}:${markWeight.get(m)}`)}
${table("DECOMPOSED", "Une lettre accentuée : `point:sa décomposition canonique`.", decomposed, ([ch, nfd]) => `${hex(ch)}:${hex(nfd)}`)}
${table("IGNORABLE", "Un caractère sans aucun poids.", ignorable, (ch) => hex(ch))}`;
writeFileSync(new URL("./table.rs", import.meta.url), out);
console.log({ simple: simple.length, variants: variants.length, expansions: expansions.length, marks: marks.length, decomposed: decomposed.length, ignorable: ignorable.length, classes: rank, digitRank });
console.log("ligatures", expansions.map(([ch, letters]) => `${ch}=${letters}`).join(" "));
console.log("variantes", variants.map(([ch, base, w, t]) => `${ch}~${base}@${w}/${t}`).join(" "));
