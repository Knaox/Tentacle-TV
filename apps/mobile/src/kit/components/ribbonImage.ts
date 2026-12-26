/**
 * Une suite de couleurs en image : un BMP d'un point d'épaisseur, écrit à la main (54 octets d'en-tête, trois par point).
 * iOS et Android le lisent tous deux, et l'étirer ne coûte rien. PUR.
 */
const ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

function base64(bytes: readonly number[]): string {
  let out = "";
  for (let i = 0; i < bytes.length; i += 3) {
    const left = bytes.length - i;
    const word = (bytes[i] << 16) | ((bytes[i + 1] ?? 0) << 8) | (bytes[i + 2] ?? 0);
    out += ALPHABET[(word >> 18) & 63] + ALPHABET[(word >> 12) & 63];
    out += left > 1 ? ALPHABET[(word >> 6) & 63] : "=";
    out += left > 2 ? ALPHABET[word & 63] : "=";
  }
  return out;
}

const le32 = (value: number) => [value & 255, (value >> 8) & 255, (value >> 16) & 255, (value >> 24) & 255];

function bgr(hex: string): [number, number, number] {
  const value = Number.parseInt(hex.slice(1, 7), 16);
  return Number.isNaN(value) ? [0, 0, 0] : [value & 255, (value >> 8) & 255, (value >> 16) & 255];
}

/** `null` : rien à montrer. */
export function ribbonUri(colors: readonly string[], vertical = false): string | null {
  if (colors.length === 0) return null;
  const width = vertical ? 1 : colors.length;
  const height = vertical ? colors.length : 1;
  // Une ligne finit sur un multiple de quatre octets ; les lignes vont de bas en haut.
  const pad = (4 - ((width * 3) % 4)) % 4;
  const ordered = vertical ? [...colors].reverse() : colors;
  const pixels: number[] = [];
  ordered.forEach((color, i) => {
    pixels.push(...bgr(color));
    if (vertical || i === width - 1) for (let p = 0; p < pad; p++) pixels.push(0);
  });
  const head = [
    0x42, 0x4d, ...le32(54 + pixels.length), 0, 0, 0, 0, ...le32(54),
    ...le32(40), ...le32(width), ...le32(height), 1, 0, 24, 0, ...le32(0), ...le32(pixels.length), ...le32(2835), ...le32(2835), ...le32(0), ...le32(0),
  ];
  return `data:image/bmp;base64,${base64([...head, ...pixels])}`;
}
