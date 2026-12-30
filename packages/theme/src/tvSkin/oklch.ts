/**
 * OKLCH → sRGB, calculé une fois en JavaScript : React Native ne lit pas les
 * couleurs `oklch()` de l'artefact. Hors du sRGB, chaque canal est rogné,
 * comme le fait un navigateur sur un écran sRGB : la valeur est la même que
 * dans la maquette. PUR.
 */

export interface Oklch {
  /** Clarté perçue, 0 à 1. */
  l: number;
  /** Chroma, 0 (gris) à 0,3 environ. */
  c: number;
  /** Teinte, en degrés. */
  h: number;
}

const encode = (v: number): number => {
  const x = Math.min(1, Math.max(0, v));
  return Math.round((x <= 0.0031308 ? 12.92 * x : 1.055 * x ** (1 / 2.4) - 0.055) * 255);
};

const decode = (v: number): number => {
  const x = v / 255;
  return x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4;
};

const toHex = (rgb: readonly number[]): string => `#${rgb.map((v) => v.toString(16).padStart(2, "0")).join("")}`;

function parseHex(hex: string): [number, number, number] {
  const n = parseInt(hex.slice(1, 7), 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

export function oklch(l: number, c: number, h: number): string {
  const rad = (h * Math.PI) / 180;
  const a = c * Math.cos(rad);
  const b = c * Math.sin(rad);
  const L = (l + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const M = (l - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const S = (l - 0.0894841775 * a - 1.291485548 * b) ** 3;
  return toHex([
    encode(4.0767416621 * L - 3.3077115913 * M + 0.2309699292 * S),
    encode(-1.2684380046 * L + 2.6097574011 * M - 0.3413193965 * S),
    encode(-0.0041960863 * L - 0.7034186147 * M + 1.707614701 * S),
  ]);
}

/** L'inverse : une couleur `#rrggbb` en OKLab (`[clarté, a, b]`). */
export function oklab([r, g, b]: readonly [number, number, number]): [number, number, number] {
  const [R, G, B] = [decode(r), decode(g), decode(b)];
  const L = Math.cbrt(0.4122214708 * R + 0.5363325363 * G + 0.0514459929 * B);
  const M = Math.cbrt(0.2119034982 * R + 0.6806995451 * G + 0.1073969566 * B);
  const S = Math.cbrt(0.0883024619 * R + 0.2817188376 * G + 0.6299787005 * B);
  return [
    0.2104542553 * L + 0.793617785 * M - 0.0040720468 * S,
    1.9779984951 * L - 2.428592205 * M + 0.4505937099 * S,
    0.0259040371 * L + 0.7827717662 * M - 0.808675766 * S,
  ];
}

export function toOklch(hex: string): Oklch {
  const [l, a, b] = oklab(parseHex(hex));
  return { l, c: Math.hypot(a, b), h: ((Math.atan2(b, a) * 180) / Math.PI + 360) % 360 };
}

/** Le milieu de deux couleurs « in oklch shorter hue » : la pièce qu'un dégradé en RVB n'a pas. */
export function oklchMiddle(from: string, to: string): string {
  const a = toOklch(from);
  const b = toOklch(to);
  const turn = ((b.h - a.h + 540) % 360) - 180;
  return oklch((a.l + b.l) / 2, (a.c + b.c) / 2, a.h + turn / 2);
}
