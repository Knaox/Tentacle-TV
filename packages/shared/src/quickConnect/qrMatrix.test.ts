import { describe, expect, it } from "vitest";
import { buildQuickConnectLink } from "./quickConnectContract";
import { qrDataPath, qrFieldMultiply, qrMask, qrMatrix, qrSvgPath, type QrMatrix } from "./qrMatrix";

/**
 * Le codeur se juge en RELISANT sa grille, comme un téléphone : le format et
 * son code correcteur, le masque défait, les blocs désentrelacés, chaque bloc
 * sans faute (syndromes nuls), puis le texte. Rien n'est repris du codeur que
 * le chemin des données et la règle des masques.
 */

const KEY = "mQ3vZ8xLr2TnYb6KcWd9HfJs4GpAe7Ui0OxRtVyNzMk";
const LINK = `tentacle://quick-connect#v=1&c=482913&k=${KEY}&s=maquette-tentacle-tv`;

/** Blocs de la correction M, par version lue : [mots de correction, blocs]. */
const LEVEL_M: Record<number, [number, number]> = { 1: [10, 1], 2: [16, 1], 5: [24, 2], 6: [16, 4], 7: [18, 4], 8: [22, 4], 11: [30, 5], 14: [24, 9], 20: [26, 16] };

function isFixed(version: number, size: number) {
  const centers: Record<number, number[]> = { 1: [], 2: [6, 18], 5: [6, 30], 6: [6, 34], 7: [6, 22, 38], 8: [6, 24, 42], 11: [6, 30, 54], 14: [6, 26, 46, 66], 20: [6, 34, 62, 90] };
  const line = centers[version];
  return (x: number, y: number) => {
    if (x === 6 || y === 6) return true;
    if ((x < 9 && y < 9) || (x >= size - 8 && y < 9) || (x < 9 && y >= size - 8)) return true;
    if (version >= 7 && ((x < 6 && y >= size - 11 && y < size - 8) || (y < 6 && x >= size - 11 && x < size - 8))) return true;
    return line.some((cx, i) =>
      line.some((cy, j) => {
        const last = line.length - 1;
        if ((i === 0 && j === 0) || (i === 0 && j === last) || (i === last && j === 0)) return false;
        return Math.abs(x - cx) <= 2 && Math.abs(y - cy) <= 2;
      }),
    );
  };
}

function read(matrix: QrMatrix): string {
  const size = matrix.length;
  const version = (size - 17) / 4;
  const at = (x: number, y: number) => (matrix[y][x] ? 1 : 0);
  // Le format, lu deux fois : autour du premier repère, puis sur les deux autres.
  const near: number[] = [0, 1, 2, 3, 4, 5].map((i) => at(8, i)).concat(at(8, 7), at(8, 8), at(7, 8), [9, 10, 11, 12, 13, 14].map((i) => at(14 - i, 8)));
  const far = [0, 1, 2, 3, 4, 5, 6, 7].map((i) => at(size - 1 - i, 8)).concat([8, 9, 10, 11, 12, 13, 14].map((i) => at(8, size - 15 + i)));
  expect(near).toEqual(far);
  const format = near.reduce<number>((value, bit, i) => value | (bit << i), 0) ^ 0x5412;
  expect(format >>> 13, "correction M").toBe(0);
  const mask = (format >>> 10) & 7;

  const bits = qrDataPath(size, isFixed(version, size)).map(([x, y]) => at(x, y) ^ (qrMask(mask, x, y) ? 1 : 0));
  const words: number[] = [];
  for (let i = 0; i + 8 <= bits.length; i += 8) words.push(bits.slice(i, i + 8).reduce((word, bit) => (word << 1) | bit, 0));

  const [eccLength, blockCount] = LEVEL_M[version];
  const longBlocks = words.length % blockCount;
  const shortLength = Math.floor(words.length / blockCount) - eccLength;
  const lengths = Array.from({ length: blockCount }, (_, i) => shortLength + (i >= blockCount - longBlocks ? 1 : 0));
  const blocks: number[][] = lengths.map(() => []);
  let next = 0;
  for (let i = 0; i <= shortLength; i += 1) lengths.forEach((length, block) => { if (i < length) blocks[block].push(words[next++]); });
  for (let i = 0; i < eccLength; i += 1) blocks.forEach((block) => block.push(words[next++]));
  for (const block of blocks) {
    for (let i = 0, root = 1; i < eccLength; i += 1, root = qrFieldMultiply(root, 2)) {
      expect(block.reduce((sum, word) => qrFieldMultiply(sum, root) ^ word, 0), "syndrome").toBe(0);
    }
  }
  const data = blocks.flatMap((block, i) => block.slice(0, lengths[i])).flatMap((word) => word.toString(2).padStart(8, "0").split("")).join("");
  expect(data.slice(0, 4), "mode octet").toBe("0100");
  const countBits = version < 10 ? 8 : 16;
  const length = parseInt(data.slice(4, 4 + countBits), 2);
  const bytes = Array.from({ length }, (_, i) => parseInt(data.slice(4 + countBits + i * 8, 12 + countBits + i * 8), 2));
  return new TextDecoder().decode(Uint8Array.from(bytes));
}

describe("le QR code", () => {
  it("se relit : du lien de la connexion rapide à une longue adresse", () => {
    for (const text of ["A", "https://tentacletv.app/c", LINK, buildQuickConnectLink({ code: "K7M4PQ2X", key: KEY, serverId: "a".repeat(32) }), "é — ok", "x".repeat(250), "y".repeat(360), "z".repeat(660)]) {
      const matrix = qrMatrix(text);
      expect(matrix, text).not.toBeNull();
      expect(read(matrix as QrMatrix)).toBe(text);
    }
  });

  it("garde ses trois repères et reste carré", () => {
    const matrix = qrMatrix(LINK) as QrMatrix;
    const size = matrix.length;
    expect(matrix.every((row) => row.length === size)).toBe(true);
    for (const [x, y] of [[0, 0], [size - 7, 0], [0, size - 7]]) {
      expect([0, 1, 2, 3, 4, 5, 6].map((i) => matrix[y + 3][x + i])).toEqual([true, false, true, true, true, false, true]);
    }
  });

  it("refuse ce qui ne tient pas, au lieu d'un code faux", () => {
    expect(qrMatrix("x".repeat(667))).toBeNull();
  });

  it("se trace en suites de modules, marge claire comprise", () => {
    expect(qrSvgPath([[true, true, false], [false, true, true], [true, false, true]], 4)).toBe(
      "M4 4h2v1h-2zM5 5h2v1h-2zM4 6h1v1h-1zM6 6h1v1h-1z",
    );
  });
});
