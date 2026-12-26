/** Le mélange de deux couleurs 0xRRGGBBAA. L'opacité pèse : un voile ne tire pas vers le noir en route. */
export function mixColor(a: number, b: number, t: number): number {
  "worklet";
  if (a === b || t <= 0) return a;
  if (t >= 1) return b;
  const alphaA = a & 255;
  const alphaB = b & 255;
  const alpha = alphaA + (alphaB - alphaA) * t;
  const weight = alpha === 0 ? t : (alphaB * t) / alpha;
  const part = (shift: number) => {
    const from = (a >>> shift) & 255;
    return Math.round(from + (((b >>> shift) & 255) - from) * weight);
  };
  return ((part(24) << 24) | (part(16) << 16) | (part(8) << 8) | Math.round(alpha)) >>> 0;
}

/** Les palettes rangées, lues à une place qui peut tomber entre deux : 1,3 est la deuxième, à 30 % de la troisième. */
export function mixTrack(track: number[][], place: number): number[] {
  "worklet";
  const last = track.length - 1;
  const at = Math.min(last, Math.max(0, place));
  const index = Math.floor(at);
  const from = track[index];
  const t = at - index;
  if (t === 0 || index === last) return from;
  const to = track[index + 1];
  const out: number[] = [];
  for (let i = 0; i < from.length; i++) out.push(mixColor(from[i], to[i], t));
  return out;
}

/**
 * Un rôle (`index`) au point où en est l'écran : de la palette qui commence à `was` vers celle qui commence à `from`, à la
 * part `turn` du chemin. Posé, il ne se mêle rien.
 */
export function colorNow(now: number[], from: number, was: number, turn: number, index: number): number {
  "worklet";
  return turn >= 1 ? now[from + index] : mixColor(now[was + index], now[from + index], turn);
}

/** La même couleur, plus légère (`alpha` de 0 à 1, multiplié). */
export function fade(color: number, alpha: number): number {
  "worklet";
  return ((color & 0xffffff00) | Math.round((color & 255) * alpha)) >>> 0;
}

/** 0xRRGGBBAA → un texte que tout le monde lit (props React). */
export function toCss(color: number): string {
  const part = (shift: number) => ((color >>> shift) & 255).toString(16).padStart(2, "0");
  return `#${part(24)}${part(16)}${part(8)}${part(0)}`;
}
