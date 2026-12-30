/**
 * LE TON D'UNE AFFICHE et l'ARC-EN-CIEL d'une bibliothèque : les règles du
 * moteur du bureau et du mobile (`core/…/appearance/picture/tone.rs`,
 * `library/wall/arrange.rs`), en TypeScript — la TV n'embarque pas le moteur.
 * Seule l'entrée change : quelques couleurs de l'EMPREINTE que Jellyfin joint à
 * chaque affiche (BlurHash), au lieu d'une petite image à lire. Module pur.
 *
 * Le ton cherche la couleur qui tient la place : une affiche orange au titre
 * bleu est orange. Rien à voir avec la peau, qui cherche une belle page.
 */

export type Rgb = readonly [number, number, number];

export interface Tone {
  /** La teinte (OKLCH, degrés) qui domine ; `null` : une affiche grise. */
  hue: number | null;
  /** Sa clarté moyenne, 0 à 1. */
  light: number;
}

const BINS = 48;
const STEP = 360 / BINS;
/** Sous cette intensité, un point n'a pas de couleur. */
const GREY = 0.03;
/** Au-delà, une couleur plus vive ne pèse pas plus : c'est la surface qui compte. */
const VIVID = 0.11;
/** Sous cette part de couleur, rapportée à sa clarté, l'affiche est grise à l'œil. */
const FAINT = 0.031;
/** Où commence l'arc-en-ciel : juste avant le rouge, entre les roses et lui. */
const FIRST_HUE = 14;

const clamp = (v: number, min: number, max: number) => Math.min(max, Math.max(min, v));
const mod = (v: number, by: number) => ((v % by) + by) % by;

/** sRGB (0 à 255) → linéaire, par table : mille affiches se lisent d'un coup. */
const LINEAR = Float64Array.from({ length: 256 }, (_, v) => {
  const x = v / 255;
  return x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4;
});

function lch([r, g, b]: Rgb): { light: number; chroma: number; hue: number } {
  const [R, G, B] = [LINEAR[r], LINEAR[g], LINEAR[b]];
  const L = Math.cbrt(0.4122214708 * R + 0.5363325363 * G + 0.0514459929 * B);
  const M = Math.cbrt(0.2119034982 * R + 0.6806995451 * G + 0.1073969566 * B);
  const S = Math.cbrt(0.0883024619 * R + 0.2817188376 * G + 0.6299787005 * B);
  const a = 1.9779984951 * L - 2.428592205 * M + 0.4505937099 * S;
  const c = 0.0259040371 * L + 0.7827717662 * M - 0.808675766 * S;
  return { light: 0.2104542553 * L + 0.793617785 * M - 0.0040720468 * S, chroma: Math.hypot(a, c), hue: mod((Math.atan2(c, a) * 180) / Math.PI, 360) };
}

/** Ce qu'un point pèse : son intensité (bornée), moins au bord du noir et du blanc, où l'œil ne la voit guère. */
const weightOf = (light: number, chroma: number) =>
  Math.min(chroma, VIVID) * clamp((light - 0.16) / 0.24, 0, 1) * clamp((1.02 - light) / 0.14, 0.15, 1);

/** Le ton d'une affiche, d'après quelques-unes de ses couleurs ; `null` sans couleur lue. */
export function toneOf(samples: readonly Rgb[]): Tone | null {
  if (samples.length === 0) return null;
  const wheel = new Array<number>(BINS).fill(0);
  let light = 0;
  for (const sample of samples) {
    const p = lch(sample);
    light += p.light;
    if (p.chroma > GREY) wheel[Math.floor(p.hue / STEP) % BINS] += weightOf(p.light, p.chroma);
  }
  light /= samples.length;
  const colour = wheel.reduce((sum, v) => sum + v, 0) / samples.length / Math.max(light, 0.05);
  if (colour < FAINT) return { hue: null, light };
  const side = (i: number, k: number) => wheel[(i + k) % BINS] + wheel[(i + BINS - k) % BINS];
  let top = 0;
  let best = -1;
  for (let i = 0; i < BINS; i++) {
    const smooth = wheel[i] + side(i, 1) * 0.75 + side(i, 2) * 0.35;
    if (smooth >= best) [top, best] = [i, smooth];
  }
  // La moyenne autour du sommet : deux affiches voisines ne tombent pas sur la même case.
  let x = 0;
  let y = 0;
  for (let k = -2; k <= 2; k++) {
    const bin = (top + BINS + k) % BINS;
    const angle = ((bin + 0.5) * STEP * Math.PI) / 180;
    x += Math.cos(angle) * wheel[bin];
    y += Math.sin(angle) * wheel[bin];
  }
  return { hue: mod((Math.atan2(y, x) * 180) / Math.PI, 360), light };
}

/** Les colorées d'abord, puis les grises, enfin celles dont on ne sait rien. */
const classOf = (tone: Tone | null) => (tone === null ? 2 : tone.hue === null ? 1 : 0);

function compare(a: Tone | null, b: Tone | null): number {
  const byClass = classOf(a) - classOf(b);
  if (byClass !== 0 || a === null || b === null) return byClass;
  if (a.hue !== null && b.hue !== null) return mod(a.hue - FIRST_HUE, 360) - mod(b.hue - FIRST_HUE, 360);
  // Les grises : de la plus claire à la plus sombre.
  return b.light - a.light;
}

/** La place de chaque affiche dans l'arc-en-ciel (les rangs d'entrée, dans l'ordre de l'écran) ; à ton égal, l'ordre reçu. */
export function rainbowOrder(tones: readonly (Tone | null)[]): number[] {
  return tones.map((_, index) => index).sort((x, y) => compare(tones[x], tones[y]) || x - y);
}
