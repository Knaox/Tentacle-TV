/**
 * Les mesures de l'ÉTALON (cf. benchEtalon) — pures. Deux listes y suffisent :
 * les conseils d'un bon conseiller, du plus sûr au moins sûr, et ce qu'il ne
 * proposerait jamais.
 */

/** Un titre servi, dans l'ordre où le compte le voit. */
export interface ServedTitle {
  key: string;
}

export interface EtalonScore {
  /** Conseils de l'étalon parmi les k premiers. */
  hits: number;
  /** Part des k premiers qui sont des conseils. */
  precision: number;
  /** « Jamais » parmi les k premiers (titres cités, ou d'un univers écarté). */
  intruders: string[];
}

export function etalonScoreAt(served: readonly ServedTitle[], k: number, advice: ReadonlySet<string>, isNever: (key: string) => boolean): EtalonScore {
  const top = served.slice(0, k);
  const hits = top.filter((t) => advice.has(t.key)).length;
  return { hits, precision: top.length ? hits / top.length : 0, intruders: top.filter((t) => isNever(t.key)).map((t) => t.key) };
}

/** Rang (0 = premier) de chaque conseil dans un classement ; null = absent. */
export function ranksOf(advice: readonly string[], ranked: readonly string[]): Array<number | null> {
  const at = new Map(ranked.map((key, i) => [key, i]));
  return advice.map((key) => at.get(key) ?? null);
}

export function median(values: readonly number[]): number | null {
  if (values.length === 0) return null;
  const sorted = [...values].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  return sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
}

/** Pourquoi un conseil n'est pas en tête : la première cause qui s'applique, de l'amont à l'aval. */
export type MissCause = "servi" | "hors-vivier" | "mal-noté" | "plafond" | "tirage";

/** Pur : la cause d'un conseil absent des titres servis, d'après son rang dans le vivier et ce que chaque étape a gardé. */
export function missCauseOf(input: { served: boolean; poolRank: number | null; window: number; capped: boolean }): MissCause {
  if (input.served) return "servi";
  if (input.poolRank === null) return "hors-vivier";
  if (input.poolRank >= input.window) return "mal-noté";
  return input.capped ? "plafond" : "tirage";
}
