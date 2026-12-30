// Les dix chiffres du pavé du code PIN, en tracés : Bricolage Grotesque 700 à sa largeur NORMALE. L'app n'embarque que
// ses coupes condensées ; dix glyphes ne valent pas un fichier de police de plus (ni une app à recompiler).
//
//   node apps/tv/scripts/generate-pin-digits.mjs
//
// La source est la coupe du bureau (OFL), dessinée pour de petits corps : à 46 points, l'axe optique de la police
// resserre ses chiffres d'un trentième (`TIGHT`). Le résultat : `redesign/screens/profiles/pinDigits.generated.ts`.
import { readFileSync, writeFileSync } from "node:fs";

const FONT = new URL("../../desktop/crates/tentacle-gpui-kit/assets/fonts/BricolageGrotesque-W700.ttf", import.meta.url);
const OUT = new URL("../src/redesign/screens/profiles/pinDigits.generated.ts", import.meta.url);

const TIGHT = 0.966;

const buf = readFileSync(FONT);
const u16 = (at) => buf.readUInt16BE(at);
const i16 = (at) => buf.readInt16BE(at);
const u32 = (at) => buf.readUInt32BE(at);
const table = {};
for (let i = 0; i < u16(4); i++) {
  const at = 12 + i * 16;
  table[buf.toString("latin1", at, at + 4)] = u32(at + 8);
}
const upm = u16(table.head + 18);
const longLoca = i16(table.head + 50) === 1;
const metrics = u16(table.hhea + 34);
const capHeight = i16(table["OS/2"] + 88);

/** cmap, format 4 : le glyphe d'un caractère. */
function glyphOf(code) {
  for (let i = 0; i < u16(table.cmap + 2); i++) {
    const sub = table.cmap + u32(table.cmap + 8 + i * 8);
    if (u16(sub) !== 4) continue;
    const segments = u16(sub + 6) / 2;
    const [ends, starts, deltas, offsets] = [14, 16 + segments * 2, 16 + segments * 4, 16 + segments * 6].map((o) => sub + o);
    for (let s = 0; s < segments; s++) {
      if (code > u16(ends + s * 2)) continue;
      if (code < u16(starts + s * 2)) return 0;
      const offset = u16(offsets + s * 2);
      if (offset === 0) return (code + i16(deltas + s * 2)) & 0xffff;
      return u16(offsets + s * 2 + offset + (code - u16(starts + s * 2)) * 2);
    }
  }
  return 0;
}

/** Un glyphe simple (glyf), en tracé SVG : courbes quadratiques, l'axe vertical vers le bas depuis la ligne de base. */
function pathOf(glyph) {
  const loca = (g) => table.glyf + (longLoca ? u32(table.loca + g * 4) : u16(table.loca + g * 2) * 2);
  let at = loca(glyph);
  const contours = i16(at);
  if (contours <= 0) throw new Error(`glyphe ${glyph} composé ou vide`);
  at += 10;
  const ends = Array.from({ length: contours }, (_, i) => u16(at + i * 2));
  at += contours * 2;
  at += 2 + u16(at);
  const count = ends.at(-1) + 1;
  const flags = [];
  while (flags.length < count) {
    const flag = buf[at++];
    flags.push(flag);
    if (flag & 8) for (let n = buf[at++]; n > 0; n--) flags.push(flag);
  }
  const axis = (short, same) => {
    let value = 0;
    return flags.map((flag) => {
      if (flag & short) value += flag & same ? buf[at++] : -buf[at++];
      else if (!(flag & same)) { value += i16(at); at += 2; }
      return value;
    });
  };
  const xs = axis(2, 16);
  const ys = axis(4, 32);
  const n = (value) => Math.round(value * 10) / 10;
  let start = 0;
  let d = "";
  for (const end of ends) {
    const points = [];
    for (let i = start; i <= end; i++) {
      const p = { x: xs[i] * TIGHT, y: -ys[i], on: (flags[i] & 1) === 1 };
      const last = points.at(-1);
      if (last && !last.on && !p.on) points.push({ x: (last.x + p.x) / 2, y: (last.y + p.y) / 2, on: true });
      points.push(p);
    }
    if (!points[0].on) throw new Error("contour qui ne commence pas sur la courbe");
    if (!points.at(-1).on) points.push(points[0]);
    d += `M${n(points[0].x)} ${n(points[0].y)}`;
    for (let i = 1; i < points.length; i++) {
      const p = points[i];
      if (p.on) d += `L${n(p.x)} ${n(p.y)}`;
      else { const to = points[++i]; d += `Q${n(p.x)} ${n(p.y)} ${n(to.x)} ${n(to.y)}`; }
    }
    d += "Z";
    start = end + 1;
  }
  return d;
}

const digits = [..."0123456789"].map((digit) => {
  const glyph = glyphOf(digit.charCodeAt(0));
  return { digit, advance: Math.round(u16(table.hmtx + Math.min(glyph, metrics - 1) * 4) * TIGHT), d: pathOf(glyph) };
});
writeFileSync(OUT, `// GÉNÉRÉ par apps/tv/scripts/generate-pin-digits.mjs — ne pas éditer à la main.\n\n`
  + `/** L'unité du dessin (le corps), et la hauteur d'un chiffre au-dessus de sa ligne de base. */\n`
  + `export const PIN_DIGIT = { em: ${upm}, height: ${capHeight} } as const;\n\n`
  + `/** Chaque chiffre : sa chasse et son tracé, la ligne de base à zéro. */\n`
  + `export const PIN_DIGITS_ART: Readonly<Record<string, { advance: number; d: string }>> = {\n`
  + digits.map(({ digit, advance, d }) => `  ${digit}: { advance: ${advance}, d: "${d}" },\n`).join("") + "};\n");
console.log(digits.map(({ digit, advance }) => `${digit} ${((advance / upm) * 46).toFixed(1)}`).join("  "), "| em", upm, "| hauteur", capHeight);
