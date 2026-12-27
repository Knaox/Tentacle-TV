/**
 * LA GRAINE d'une fiche : ce que la carte touchée savait déjà. L'écran qui s'ouvre montre son nom et son image tout de
 * suite, et la vue de l'extension prend la suite au même endroit. Les dernières seulement : ce n'est pas un cache.
 */
import type { ViewBadge } from "../types";

export interface Seed {
  title: string;
  /** Une adresse affichable. */
  image?: string | null;
  backdrop?: string | null;
  note?: string | null;
  badges?: readonly ViewBadge[];
}

const seeds = new Map<string, Seed>();
const KEPT = 12;

export function sow(key: string, seed: Seed): void {
  seeds.delete(key);
  seeds.set(key, seed);
  if (seeds.size > KEPT) seeds.delete(seeds.keys().next().value!);
}

export const seedOf = (key: string): Seed | null => seeds.get(key) ?? null;
