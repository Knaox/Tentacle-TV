/**
 * UN QR CODE, en pur calcul : une adresse entre, une grille de modules sort.
 * Pour les clients qui n'ont ni le moteur (son encodeur est en Rust :
 * `session/rapid/qr.rs`) ni de quoi embarquer une dépendance de plus — la TV
 * dessine ainsi le lien de la connexion rapide.
 *
 * ISO/IEC 18004, réduit à ce qui sert ici : le mode OCTET (une adresse), la
 * correction M (15 %), les versions 1 à 20 (jusqu'à 666 octets), et le masque
 * au plus faible score de pénalité. `qrMatrix.test.ts` relit la grille comme le
 * ferait un téléphone.
 */

/** Une grille carrée de modules : `true` est sombre. */
export type QrMatrix = readonly (readonly boolean[])[];

/** Correction M, par version (1 à 20) : mots de correction d'un bloc, puis nombre de blocs. */
const ECC_WORDS = [10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26];
const ECC_BLOCKS = [1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16];
/** Les deux bits du niveau M dans l'information de format. */
const LEVEL_BITS = 0;

/** Les modules que les données occupent, correction comprise, une fois les motifs posés. */
function rawModules(version: number): number {
  let count = (16 * version + 128) * version + 64;
  if (version >= 2) {
    const align = Math.floor(version / 7) + 2;
    count -= (25 * align - 10) * align - 55;
    if (version >= 7) count -= 36;
  }
  return count;
}

const totalWords = (version: number) => Math.floor(rawModules(version) / 8);
const dataWords = (version: number) => totalWords(version) - ECC_WORDS[version - 1] * ECC_BLOCKS[version - 1];

/** L'adresse en octets UTF-8 (sans `TextEncoder`, que Hermes n'a pas toujours). */
function utf8(text: string): number[] {
  return Array.from(unescape(encodeURIComponent(text)), (char) => char.charCodeAt(0));
}

/** Produit dans GF(256), polynôme 0x11D. */
export function qrFieldMultiply(a: number, b: number): number {
  let product = 0;
  for (let bit = 7; bit >= 0; bit -= 1) {
    product = (product << 1) ^ ((product >>> 7) * 0x11d);
    if ((b >>> bit) & 1) product ^= a;
  }
  return product & 0xff;
}

function generator(degree: number): number[] {
  const poly = Array<number>(degree).fill(0);
  poly[degree - 1] = 1;
  let root = 1;
  for (let i = 0; i < degree; i += 1) {
    for (let j = 0; j < degree; j += 1) {
      poly[j] = qrFieldMultiply(poly[j], root);
      if (j + 1 < degree) poly[j] ^= poly[j + 1];
    }
    root = qrFieldMultiply(root, 2);
  }
  return poly;
}

function remainder(data: readonly number[], divisor: readonly number[]): number[] {
  const rest = Array<number>(divisor.length).fill(0);
  for (const word of data) {
    const factor = word ^ (rest.shift() as number);
    rest.push(0);
    divisor.forEach((coefficient, i) => {
      rest[i] ^= qrFieldMultiply(coefficient, factor);
    });
  }
  return rest;
}

/** Les mots de données : l'en-tête, les octets, le bourrage. */
function encodeData(bytes: readonly number[], version: number): number[] {
  const bits: number[] = [];
  const push = (value: number, length: number) => {
    for (let i = length - 1; i >= 0; i -= 1) bits.push((value >>> i) & 1);
  };
  push(0b0100, 4);
  push(bytes.length, version < 10 ? 8 : 16);
  for (const byte of bytes) push(byte, 8);
  const capacity = dataWords(version) * 8;
  push(0, Math.min(4, capacity - bits.length));
  push(0, (8 - (bits.length % 8)) % 8);
  const words: number[] = [];
  for (let i = 0; i < bits.length; i += 8) words.push(bits.slice(i, i + 8).reduce((word, bit) => (word << 1) | bit, 0));
  for (let pad = 0xec; words.length < dataWords(version); pad ^= 0xec ^ 0x11) words.push(pad);
  return words;
}

/** Coupés en blocs, chacun suivi de sa correction, puis entrelacés. */
function interleave(data: readonly number[], version: number): number[] {
  const blockCount = ECC_BLOCKS[version - 1];
  const eccLength = ECC_WORDS[version - 1];
  const total = totalWords(version);
  const shortBlocks = blockCount - (total % blockCount);
  const shortLength = Math.floor(total / blockCount) - eccLength;
  const divisor = generator(eccLength);
  const blocks: number[][] = [];
  const corrections: number[][] = [];
  for (let i = 0, at = 0; i < blockCount; i += 1) {
    const length = shortLength + (i < shortBlocks ? 0 : 1);
    const block = data.slice(at, at + length);
    at += length;
    blocks.push(block);
    corrections.push(remainder(block, divisor));
  }
  const out: number[] = [];
  for (let i = 0; i <= shortLength; i += 1) for (const block of blocks) if (i < block.length) out.push(block[i]);
  for (let i = 0; i < eccLength; i += 1) for (const correction of corrections) out.push(correction[i]);
  return out;
}

function alignmentCenters(version: number, size: number): number[] {
  if (version === 1) return [];
  const count = Math.floor(version / 7) + 2;
  const step = Math.ceil((version * 4 + 4) / (count * 2 - 2)) * 2;
  const centers = [6];
  for (let at = size - 7; centers.length < count; at -= step) centers.splice(1, 0, at);
  return centers;
}

const MASKS: ReadonlyArray<(x: number, y: number) => boolean> = [
  (x, y) => (x + y) % 2 === 0,
  (_x, y) => y % 2 === 0,
  (x) => x % 3 === 0,
  (x, y) => (x + y) % 3 === 0,
  (x, y) => (Math.floor(x / 3) + Math.floor(y / 2)) % 2 === 0,
  (x, y) => ((x * y) % 2) + ((x * y) % 3) === 0,
  (x, y) => (((x * y) % 2) + ((x * y) % 3)) % 2 === 0,
  (x, y) => (((x + y) % 2) + ((x * y) % 3)) % 2 === 0,
];

/** Le masque d'un numéro : le test le défait avec la même règle. */
export const qrMask = (mask: number, x: number, y: number): boolean => MASKS[mask](x, y);

interface Canvas {
  size: number;
  dark: boolean[][];
  /** Les modules d'un motif : ni données, ni masque. */
  fixed: boolean[][];
}

function drawFormat({ size, dark, fixed }: Canvas, mask: number): void {
  const data = (LEVEL_BITS << 3) | mask;
  let rest = data;
  for (let i = 0; i < 10; i += 1) rest = (rest << 1) ^ ((rest >>> 9) * 0x537);
  const bits = ((data << 10) | rest) ^ 0x5412;
  const put = (x: number, y: number, on: boolean) => {
    dark[y][x] = on;
    fixed[y][x] = true;
  };
  const bit = (i: number) => ((bits >>> i) & 1) === 1;
  for (let i = 0; i <= 5; i += 1) put(8, i, bit(i));
  put(8, 7, bit(6));
  put(8, 8, bit(7));
  put(7, 8, bit(8));
  for (let i = 9; i < 15; i += 1) put(14 - i, 8, bit(i));
  for (let i = 0; i < 8; i += 1) put(size - 1 - i, 8, bit(i));
  for (let i = 8; i < 15; i += 1) put(8, size - 15 + i, bit(i));
  put(8, size - 8, true);
}

function drawPatterns(version: number): Canvas {
  const size = version * 4 + 17;
  const grid = () => Array.from({ length: size }, () => Array<boolean>(size).fill(false));
  const canvas: Canvas = { size, dark: grid(), fixed: grid() };
  const put = (x: number, y: number, on: boolean) => {
    if (x < 0 || y < 0 || x >= size || y >= size) return;
    canvas.dark[y][x] = on;
    canvas.fixed[y][x] = true;
  };
  for (let i = 0; i < size; i += 1) {
    put(6, i, i % 2 === 0);
    put(i, 6, i % 2 === 0);
  }
  // Les trois repères des coins, marge claire comprise.
  for (const [cx, cy] of [[3, 3], [size - 4, 3], [3, size - 4]]) {
    for (let dy = -4; dy <= 4; dy += 1) {
      for (let dx = -4; dx <= 4; dx += 1) {
        const ring = Math.max(Math.abs(dx), Math.abs(dy));
        put(cx + dx, cy + dy, ring !== 2 && ring !== 4);
      }
    }
  }
  const centers = alignmentCenters(version, size);
  const last = centers.length - 1;
  centers.forEach((cx, i) =>
    centers.forEach((cy, j) => {
      if ((i === 0 && j === 0) || (i === 0 && j === last) || (i === last && j === 0)) return;
      for (let dy = -2; dy <= 2; dy += 1) for (let dx = -2; dx <= 2; dx += 1) put(cx + dx, cy + dy, Math.max(Math.abs(dx), Math.abs(dy)) !== 1);
    }),
  );
  if (version >= 7) {
    let rest = version;
    for (let i = 0; i < 12; i += 1) rest = (rest << 1) ^ ((rest >>> 11) * 0x1f25);
    const bits = (version << 12) | rest;
    for (let i = 0; i < 18; i += 1) {
      const on = ((bits >>> i) & 1) === 1;
      const near = size - 11 + (i % 3);
      const far = Math.floor(i / 3);
      put(near, far, on);
      put(far, near, on);
    }
  }
  // La place du format, prise avant les données.
  drawFormat(canvas, 0);
  return canvas;
}

/** Le chemin des données : deux colonnes à la fois, de droite à gauche, en montant puis en descendant. */
export function qrDataPath(size: number, isFixed: (x: number, y: number) => boolean): Array<readonly [number, number]> {
  const path: Array<readonly [number, number]> = [];
  for (let right = size - 1; right >= 1; right -= 2) {
    if (right === 6) right = 5;
    const upward = ((right + 1) & 2) === 0;
    for (let step = 0; step < size; step += 1) {
      const y = upward ? size - 1 - step : step;
      for (const x of [right, right - 1]) if (!isFixed(x, y)) path.push([x, y]);
    }
  }
  return path;
}

/** Un repère de coin relu par erreur dans les données : 1:1:3:1:1 bordé de quatre clairs. */
const FALSE_FINDERS = ["10111010000", "00001011101"];

/** La pénalité d'une grille masquée (les quatre règles de la norme). */
function penalty(dark: readonly (readonly boolean[])[]): number {
  const size = dark.length;
  const rows = dark.map((row) => row.map((on) => (on ? "1" : "0")).join(""));
  const columns = rows.map((_, x) => rows.map((row) => row[x]).join(""));
  let score = 0;
  for (const line of [...rows, ...columns]) {
    for (const run of line.match(/0{5,}|1{5,}/g) ?? []) score += run.length - 2;
    for (const pattern of FALSE_FINDERS) for (let at = line.indexOf(pattern); at >= 0; at = line.indexOf(pattern, at + 1)) score += 40;
  }
  for (let y = 0; y < size - 1; y += 1) {
    for (let x = 0; x < size - 1; x += 1) {
      const on = dark[y][x];
      if (on === dark[y][x + 1] && on === dark[y + 1][x] && on === dark[y + 1][x + 1]) score += 3;
    }
  }
  const total = size * size;
  const filled = rows.reduce((sum, row) => sum + (row.match(/1/g)?.length ?? 0), 0);
  return score + Math.floor(Math.abs(filled * 20 - total * 10) / total) * 10;
}

/** La grille d'un texte ; `null` s'il ne tient pas (au-delà de 666 octets). */
export function qrMatrix(text: string): QrMatrix | null {
  const bytes = utf8(text);
  const version = ECC_WORDS.findIndex((_, index) => {
    const header = 4 + (index + 1 < 10 ? 8 : 16);
    return Math.ceil((header + bytes.length * 8) / 8) <= dataWords(index + 1);
  }) + 1;
  if (version === 0) return null;
  const words = interleave(encodeData(bytes, version), version);
  const canvas = drawPatterns(version);
  const { size, dark, fixed } = canvas;
  const path = qrDataPath(size, (x, y) => fixed[y][x]);
  path.forEach(([x, y], i) => {
    dark[y][x] = i < words.length * 8 && ((words[i >>> 3] >>> (7 - (i & 7))) & 1) === 1;
  });
  let best: { score: number; dark: boolean[][] } | null = null;
  for (let mask = 0; mask < MASKS.length; mask += 1) {
    const masked = dark.map((row) => [...row]);
    for (const [x, y] of path) if (qrMask(mask, x, y)) masked[y][x] = !masked[y][x];
    drawFormat({ size, dark: masked, fixed }, mask);
    const score = penalty(masked);
    if (best === null || score < best.score) best = { score, dark: masked };
  }
  return best?.dark ?? null;
}

/** Les modules sombres en un tracé SVG (`M…h…v1h-…z`) : un rectangle par suite, jamais un par module. */
export function qrSvgPath(matrix: QrMatrix, quietZone = 0): string {
  let path = "";
  matrix.forEach((row, y) => {
    for (let x = 0; x < row.length; x += 1) {
      if (!row[x]) continue;
      let width = 1;
      while (row[x + width]) width += 1;
      path += `M${x + quietZone} ${y + quietZone}h${width}v1h-${width}z`;
      x += width;
    }
  });
  return path;
}
