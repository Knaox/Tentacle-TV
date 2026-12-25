#!/usr/bin/env node
// La chorégraphie de l'ouverture du bureau a UNE source : celle du mobile et de la TV,
// `packages/shared/src/brandIntro/` (courbes, pistes, attente, géométrie). Ce script l'échantillonne — comme la vue
// native, par le même `sampleIntro` — et écrit les tableaux et le dessin du logo que l'ouverture GPUI lit :
// `apps/desktop/crates/tentacle-gpui-shell/src/opening/score.rs`.
//
//   node apps/desktop/tools/gen-opening.mjs           # régénère
//   node apps/desktop/tools/gen-opening.mjs --check   # refuse un fichier qui n'est plus celui de la source
//
// Ce qui dépend de la FENÊTRE (la fenêtre allumée, le cadrage de départ, le zoom d'arrivée) n'est pas un tableau : le
// bureau le calcule (`opening/camera.rs`), tenu par les cas de parité écrits ici aussi (`CAMERA_CASES`).
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const OUT = resolve(root, "apps/desktop/crates/tentacle-gpui-shell/src/opening/score.rs");
const INTRO = resolve(root, "packages/shared/src/brandIntro");
// Écrit par `brand/generate-svg.py` : le dessin ne se retouche ni là, ni ici.
const ART = resolve(root, "apps/tv/src/components/icons/tentacleArt.generated.ts");
const check = process.argv.includes("--check");

const bundle = await build({
  stdin: {
    contents: ["bootIntro", "bootSound", "introCamera", "introGeometry", "introHold", "introSamples", "introTimeline"]
      .map((name) => `export * from ${JSON.stringify(resolve(INTRO, `${name}.ts`))};`)
      .concat(`export * as art from ${JSON.stringify(ART)};`)
      .concat(`export { TV_ACCENT } from ${JSON.stringify(resolve(root, "packages/theme/src/tokens/tvStage.ts"))};`)
      .join("\n"),
    resolveDir: root,
  },
  bundle: true,
  write: false,
  format: "esm",
  platform: "neutral",
  logLevel: "silent",
});
const intro = await import(`data:text/javascript;base64,${Buffer.from(bundle.outputFiles[0].text).toString("base64")}`);
const { art } = intro;

/** Un nombre de Rust : cinq décimales suffisent (un dix-millième d'unité ne se voit pas à l'arrivée). */
function num(value) {
  const text = String(Number(value.toFixed(5)) || 0);
  return /[.e]/.test(text) ? text : `${text}.0`;
}

/** Une liste, repliée à 116 colonnes. */
function list(items, indent) {
  const lines = [];
  let line = "";
  for (const item of items) {
    if (line && indent.length + line.length + item.length + 2 > 116) {
      lines.push(line);
      line = "";
    }
    line += `${line ? " " : ""}${item},`;
  }
  if (line) lines.push(line);
  return lines.length === 1 && lines[0].length < 80 ? `&[${lines[0].slice(0, -1)}]` : `&[\n${lines.map((l) => `${indent}${l}`).join("\n")}\n${indent.slice(4)}]`;
}

/** Un canal : sa queue constante tombe (la lecture tient la dernière valeur). */
function channel(values, indent) {
  let end = values.length;
  while (end > 1 && num(values[end - 1]) === num(values[end - 2])) end -= 1;
  return list(values.slice(0, end).map(num), indent);
}

const KEYS = { x: "X", y: "Y", rotate: "Rotate", scale: "Scale", scaleY: "ScaleY" };
const point = ({ x, y }) => `(${num(x)}, ${num(y)})`;
const rect = ({ x, y, width, height, rx }) => `Rect { x: ${num(x)}, y: ${num(y)}, width: ${num(width)}, height: ${num(height)}, radius: ${num(rx)} }`;

function track(name, doc, pivot, channels) {
  const moves = channels.order
    .filter((key) => channels.values[key])
    .map((key) => `        (Move::${KEYS[key]}, ${channel(channels.values[key], "            ")}),`)
    .join("\n");
  return `/// ${doc}\npub(super) static ${name}: Track = Track {\n    pivot: ${point(pivot)},\n    moves: &[\n${moves}\n    ],\n    opacity: ${channel(channels.opacity, "        ")},\n};\n`;
}

function loop(name, doc, pivot, samples) {
  const own = track(name, doc, pivot, samples).replace(`static ${name}: Track = Track {`, `static ${name}: Loop = Loop {`);
  return own.replace(/\n\};\n$/, `\n    count: ${samples.count},\n    period: ${num(samples.period)},\n    delay: ${num(samples.delay)},\n    base: ${num(samples.baseOpacity)},\n};\n`);
}

const geometry = intro.introGeometry(art);
// La caméra du tableau n'est pas celle d'une fenêtre : de 1 à 1, un décalage de 1 — il en reste la part à rendre.
const unit = { from: { zoom: 1, offsetX: 1, offsetY: 1 }, to: { zoom: 1, offsetX: 0, offsetY: 0 } };
const samples = intro.sampleIntro(geometry, unit);
const hold = intro.sampleIntroHold(geometry);
const times = Array.from({ length: samples.count }, (_, index) => index * samples.step);
const tracks = intro.introTracks(geometry);

const T = intro.INTRO_TIMING;
const out = [];
out.push(`//! GÉNÉRÉ par \`apps/desktop/tools/gen-opening.mjs\` depuis \`packages/shared/src/brandIntro/\` et le dessin de \`brand/\` —
//! ne pas éditer à la main. Un échantillon toutes les \`STEP\` ms ; unités du logo (240 × 240), degrés.
use super::track::{Circle, Fill, Loop, Move, Rect, Stop, Track};

/// Le pas des tableaux (ms).
pub(super) const STEP: f32 = ${num(samples.step)};
/// Avant, il n'y a que l'encre et la lueur qui monte.
pub(super) const BODY_AT: f32 = ${num(T.body.at)};
/// Il s'arrête ici, juste avant l'appui, tant que le premier écran n'est pas prêt.
pub(super) const HOLD_AT: f32 = ${num(intro.INTRO_HOLD_AT)};
/// L'appui sur lecture (le « ta » du mobile).
pub(super) const PRESS_AT: f32 = ${num(T.press.at)};
/// Le fichier du son commence par la vague : il part ce temps AVANT l'appui (ms), pour que son « ta » y tombe.
pub(super) const SOUND_LEAD: f32 = ${num(T.press.at - intro.BOOT_SOUND_FILE_AT)};
/// L'écran s'allume (le « dum »).
pub(super) const LIT_AT: f32 = ${num(T.tvOn)};
/// L'app est à l'échelle 1.
pub(super) const END_AT: f32 = ${num(T.end)};
/// Le premier écran prêt, l'heure de l'appui est sûre dès cet instant : de quoi y caler un son.
pub(super) const CUE_AT: f32 = ${num(intro.BOOT_SOUND_REQUEST_AT)};
/// Après l'attente, la reprise se fait ce temps après la décision, pour la même raison.
pub(super) const RELEASE: f32 = ${num(intro.BOOT_INTRO_RELEASE_DELAY_MS)};
/// Le scintillement de l'attente s'éteint en ce temps, à la reprise.
pub(super) const IDLE_FADE: f32 = ${num(intro.BOOT_INTRO_IDLE_FADE_MS)};
/// L'attente la plus longue : au-delà, il plonge dans ce qui est là.
pub(super) const MAX_HOLD: f32 = ${num(intro.BOOT_INTRO_MAX_HOLD_MS)};

/// La vitre : l'intérieur du cadre.
pub(super) const INNER: Rect = ${rect(geometry.inner)};
/// Le bord extérieur du cadre.
pub(super) const OUTER: Rect = ${rect(geometry.outer)};
/// Le centre de l'écran : ce que la caméra vise.
pub(super) const TARGET: (f32, f32) = ${point(geometry.target)};
/// Le bouton lecture : le cercle qui ouvre la vitre en part.
pub(super) const PLAY: (f32, f32) = ${point(geometry.play)};
/// Du bouton au coin de l'écran le plus lointain.
pub(super) const REACH: f32 = ${num(geometry.reach)};
/// Le milieu du logo entier, chapeau compris, et sa hauteur.
pub(super) const LOGO_CENTER: (f32, f32) = ${point(geometry.logo.center)};
pub(super) const LOGO_UNITS: f32 = ${num(geometry.logo.units)};
`);

const cases = [];
for (const [vw, vh] of [[1440, 900], [960, 600], [1512, 982], [1920, 1080], [3440, 1440], [1100, 1400]]) {
  const lit = intro.introGeometry(art, vw / vh);
  const plan = intro.introCameraPlan(vw, vh, lit);
  cases.push(`    (${num(vw)}, ${num(vh)}, ${rect(lit.lit)}, ${num(plan.from.zoom)}, ${num(plan.from.offsetX)}, ${num(plan.from.offsetY)}),`);
}
out.push(`/// Les cas de parité de la caméra : fenêtre, fenêtre allumée, zoom et décalage de départ (l'arrivée est à nous, \`camera.rs\`).
#[cfg(test)]
pub(super) static CAMERA_CASES: &[(f32, f32, Rect, f32, f32, f32)] = &[
${cases.join("\n")}
];
`);

out.push(`/// L'avancement de la plongée, passé par sa courbe (0 → 1).
pub(super) static DIVE: &[f32] = ${channel(times.map(intro.zoomEasedAt), "    ")};
/// Ce qui reste du décalage de départ (1 → 0).
pub(super) static DRIFT: &[f32] = ${channel(samples.camera.offsetX, "    ")};
/// L'ouverture du cercle (0 → 1 : le coin de l'écran le plus lointain).
pub(super) static REVEAL: &[f32] = ${channel(samples.reveal, "    ")};
/// Les bras avant filent plus vite que le reste pendant la plongée : leur échelle, leur opacité.
pub(super) static ARMS_AWAY_SCALE: &[f32] = ${channel(samples.armsAway.scale, "    ")};
pub(super) static ARMS_AWAY_OPACITY: &[f32] = ${channel(samples.armsAway.opacity, "    ")};
`);

const TRACKS = [
  ["glow", "La lueur de la nuit."],
  ["body", "Le corps : la tête, le cadre, la vitre, le visage, le bouton."],
  ["backArm0", "Le bras arrière gauche."],
  ["backArm1", "Le bras arrière droit."],
  ["frontArm0", "Le bras avant gauche."],
  ["frontArm1", "Le bras avant droit."],
  ["eye0", "Le clin d'œil, à gauche."],
  ["eye1", "Le clin d'œil, à droite."],
  ["ring", "L'onde qui part du bouton."],
  ["play", "Le bouton lecture."],
  ["flash", "L'éclair de l'allumage."],
  ["hat", "Le chapeau."],
];
// « PLAY » est déjà le point d'où part le cercle.
const constant = (id) => (id === "play" ? "PLAY_BUTTON" : id.replace(/([A-Z])/g, "_$1").replace(/(\d)/, "_$1").toUpperCase());
if (JSON.stringify(samples.parts.head) !== JSON.stringify(samples.parts.body)) throw new Error("la tête ne suit plus le corps");
for (const [id, doc] of TRACKS) out.push(track(constant(id), doc, tracks[id].pivot, samples.parts[id]));

const loops = intro.introHoldLoops(geometry);
out.push(loop("HOLD_PLAY", "L'attente : le bouton bat.", loops.play.pivot, hold.play));
out.push(loop("HOLD_RING", "L'attente : une onde en part.", loops.ring.pivot, hold.ring));
out.push(loop("HOLD_EYE_0", "L'attente : il cligne de l'œil gauche.", loops.eyes[0].pivot, hold.eyes[0]));
out.push(loop("HOLD_EYE_1", "L'attente : et du droit.", loops.eyes[1].pivot, hold.eyes[1]));
hold.sparkles.forEach((sparkle, index) => {
  const at = intro.sparkleCenter(geometry.play, index);
  out.push(loop(`SPARKLE_${index}`, `L'attente : une étincelle (son pivot est son centre), la n° ${index + 1}.`, at, sparkle));
});
out.push(`/// Le rayon de chaque étincelle, et si elle est rose.
pub(super) static SPARKLES: [(&Loop, f32, bool); ${intro.SPARKLES.length}] = [
${intro.SPARKLES.map((sparkle, index) => `    (&SPARKLE_${index}, ${num(sparkle.radius)}, ${sparkle.pink}),`).join("\n")}
];
/// Une étoile à quatre branches, de rayon 1.
pub(super) static SPARKLE_PATH: &str = ${JSON.stringify(intro.SPARKLE_PATH)};
`);

// ── Le dessin ────────────────────────────────────────────────────────────────────────────────────────────────
function color(hex, opacity = 1) {
  const full = hex.length === 4 ? hex.slice(1).replace(/./g, "$&$&") : hex.slice(1);
  return `0x${(full + Math.round(opacity * 255).toString(16).padStart(2, "0")).toUpperCase().replace(/(....)(....)/, "$1_$2")}`;
}
const circles = (items) => `&[${items.map((c) => `Circle { x: ${num(c.cx)}, y: ${num(c.cy)}, rx: ${num(c.rx ?? c.r)}, ry: ${num(c.ry ?? c.r)} }`).join(", ")}]`;
const GRADIENTS = { gV: "LIVERY", gHd: "HEAD", gA: "ARM", gT: "GLASS", gS: "SHINE", gP: "PLAY", gH: "HAT" };
for (const [id, name] of Object.entries(GRADIENTS)) {
  const spec = art.LOGO_GRADIENTS[id];
  const stops = spec.stops.map((stop) => `Stop { at: ${num(stop.offset)}, color: ${color(stop.color, stop.opacity ?? 1)} }`);
  // Un dégradé vertical ne dit pas toujours son x : seul compte son sens.
  out.push(`pub(super) static ${name}_FILL: Fill = Fill { from: (${num(spec.x1)}, ${num(spec.y1)}), to: (${num(spec.x2)}, ${num(spec.y2)}), stops: &[${stops.join(", ")}] };`);
}
const hat = art.HAT_TRANSFORM.match(/-?[\d.]+/g).map(Number);
if (hat.length !== 6 || !/^translate\(.*\) rotate\(.*\) scale\(.*\) translate\(.*\)$/.test(art.HAT_TRANSFORM)) throw new Error("le repère du chapeau a changé de forme");
// « translate(120 33) rotate(-8) scale(0.64) translate(-120 -48) »
out.push(`
pub(super) static HEAD_PATH: &str = ${JSON.stringify(art.HEAD_PATH)};
pub(super) static SHINE_PATH: &str = ${JSON.stringify(art.SHINE_PATH)};
pub(super) static PLAY_PATH: &str = ${JSON.stringify(art.PLAY_PATH)};
pub(super) static SMILE_PATH: &str = ${JSON.stringify(art.SMILE_PATH)};
pub(super) static HAT_PATH: &str = ${JSON.stringify(art.HAT_PATH)};
pub(super) static HAT_BAND_PATH: &str = ${JSON.stringify(art.HAT_BAND_PATH)};
pub(super) static SKULL_PATH: &str = ${JSON.stringify(art.SKULL_PATH)};
/// Le chapeau vit dans son repère : posé en \`HAT_AT\`, tourné, réduit, son origine en \`HAT_FROM\`.
pub(super) const HAT_AT: (f32, f32) = (${num(hat[0])}, ${num(hat[1])});
pub(super) const HAT_TURN: f32 = ${num(hat[2])};
pub(super) const HAT_SCALE: f32 = ${num(hat[3])};
pub(super) const HAT_FROM: (f32, f32) = (${num(-hat[4])}, ${num(-hat[5])});
pub(super) static FRONT_ARM_PATHS: [&str; 2] = [
${art.FRONT_ARM_PATHS.map((d) => `    ${JSON.stringify(d)},`).join("\n")}
];
pub(super) static BACK_ARM_PATHS: [&str; 2] = [
${art.BACK_ARM_PATHS.map((d) => `    ${JSON.stringify(d)},`).join("\n")}
];
pub(super) static EYE_WHITES: &[Circle] = ${circles(art.EYE_WHITES)};
pub(super) static EYE_PUPILS: &[Circle] = ${circles(art.EYE_PUPILS)};
pub(super) static EYE_GLINTS: &[Circle] = ${circles(art.EYE_GLINTS)};
pub(super) static CHEEKS: &[Circle] = ${circles(art.CHEEKS)};
/// Les ventouses, bras gauche puis bras droit.
pub(super) static SUCKERS: [&[Circle]; 2] = [
    ${circles(art.SUCKERS.filter((cup) => cup.cx < 120))},
    ${circles(art.SUCKERS.filter((cup) => cup.cx >= 120))},
];
pub(super) const INK: u32 = ${color(art.LOGO_INK)};
pub(super) const CHEEK: u32 = ${color(art.LOGO_COLORS.cheek, art.LOGO_COLORS.cheekOpacity)};
pub(super) const SKULL: u32 = ${color(art.LOGO_COLORS.skull)};
pub(super) const SKULL_EYES: u32 = ${color(art.LOGO_COLORS.skullEyes)};
pub(super) const SUCKER: u32 = ${color(art.LOGO_COLORS.sucker, art.LOGO_COLORS.suckerOpacity)};
/// Le rose, le rose clair et le violet de marque : la lueur, l'éclair, les étincelles.
pub(super) const ACCENT: u32 = ${color(intro.TV_ACCENT.base)};
pub(super) const ACCENT_LIGHT: u32 = ${color(intro.TV_ACCENT.light)};
pub(super) const ACCENT_DEEP: u32 = ${color(intro.TV_ACCENT.deep)};`);

const text = `${out.join("\n")}\n`;
if (check) {
  if (readFileSync(OUT, "utf8") !== text) {
    console.error("opening/score.rs n'est plus celui de la source : node apps/desktop/tools/gen-opening.mjs");
    process.exit(1);
  }
  console.log("opening/score.rs : à jour");
} else {
  writeFileSync(OUT, text);
  console.log(`opening/score.rs : ${text.length} caractères, ${text.split("\n").length} lignes`);
}
