/**
 * LE GESTE d'« Affiner », sur le fil d'interface : ce que le doigt décide en lâchant, et où la carte s'en va. La carte vise
 * là où sa vitesse la mènerait : un petit geste vif part, un grand geste qui revient ne juge pas. PUR.
 */
import type { Verdict } from "./useRefineDeck";

/** Ce que la vitesse ajoute à la place, en secondes. */
const CARRY = 0.14;
const SIDE = 130;
const UP = 150;
const DOWN = 170;

/** `binary` : ni « coup de cœur » ni « passer », un geste vers le haut ou le bas ne juge pas. */
export function verdictOf(x: number, y: number, vx: number, vy: number, binary = false): Verdict | null {
  "worklet";
  const px = x + vx * CARRY;
  const py = y + vy * CARRY;
  if (Math.abs(px) > SIDE && Math.abs(px) > Math.abs(py)) return px > 0 ? "like" : "dislike";
  if (binary || Math.abs(py) <= Math.abs(px)) return null;
  if (py < -UP) return "superlike";
  return py > DOWN ? "skip" : null;
}

/** De 0 à 1 : à quel point ce verdict se lit déjà sur la carte. */
export function stampOf(verdict: Verdict, x: number, y: number): number {
  "worklet";
  const side = Math.abs(x) >= Math.abs(y);
  const along = verdict === "like" ? (side ? x : 0) : verdict === "dislike" ? (side ? -x : 0) : verdict === "superlike" ? (side ? 0 : -y) : side ? 0 : y;
  return Math.min(1, Math.max(0, (along - 14) / 80));
}

/** Hors de l'écran, du côté du verdict. */
export function exitOf(verdict: Verdict, width: number, height: number): { x: number; y: number } {
  "worklet";
  switch (verdict) {
    case "like": return { x: width * 1.25, y: 40 };
    case "dislike": return { x: -width * 1.25, y: 40 };
    case "superlike": return { x: 0, y: -height * 1.1 };
    case "skip": return { x: 0, y: height * 1.1 };
  }
}
