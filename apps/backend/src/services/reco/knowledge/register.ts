import type { TitleProfile } from "./tasteVector";
import { audienceShare } from "./kinship";
import type { Audience } from "./titleKnowledge";

/**
 * Le REGISTRE d'un compte : l'exigence et le public de ce qu'il aime. Deux comptes qui
 * regardent de la science-fiction n'attendent pas la même chose — l'un du grand spectacle,
 * l'autre du cinéma d'auteur — et le genre seul ne les distingue pas.
 */
export interface AccountRegister {
  /** Exigence du bas et du haut de ce qu'il aime (quantiles pondérés). */
  low: number;
  high: number;
  /** Part de chaque public. */
  audiences: ReadonlyMap<Audience, number>;
}

/** Titres décrits exigés pour lire un registre. */
const MIN_TITLES = 4;
const LOW_QUANTILE = 0.15;
const HIGH_QUANTILE = 0.9;
/** Marge avant qu'un écart d'exigence compte, et étendue où il compte en plein. */
const LEVEL_MARGIN = 0.4;
const LEVEL_SPAN = 1.6;
/** Trop exigeant éloigne moins que trop creux : on peut s'élever, rarement s'abaisser. */
const ABOVE_SHARE = 0.7;

function weightedQuantile(values: Array<{ v: number; w: number }>, q: number): number {
  const sorted = [...values].sort((a, b) => a.v - b.v);
  const total = sorted.reduce((s, x) => s + x.w, 0);
  let acc = 0;
  for (const x of sorted) {
    acc += x.w;
    if (acc >= q * total) return x.v;
  }
  return sorted[sorted.length - 1].v;
}

/** Pur : le registre d'un compte d'après ses titres aimés décrits ; `null` s'il y en a trop peu. */
export function accountRegister(loved: ReadonlyArray<{ profile: TitleProfile; weight: number }>): AccountRegister | null {
  const known = loved.filter((l) => l.profile.trust >= 1 && l.profile.level != null && l.weight > 0);
  if (known.length < MIN_TITLES) return null;
  const levels = known.map((l) => ({ v: l.profile.level!, w: l.weight }));
  const audiences = new Map<Audience, number>();
  let total = 0;
  for (const l of known) {
    if (!l.profile.audience) continue;
    audiences.set(l.profile.audience, (audiences.get(l.profile.audience) ?? 0) + l.weight);
    total += l.weight;
  }
  for (const [a, w] of audiences) audiences.set(a, w / Math.max(1e-9, total));
  return { low: weightedQuantile(levels, LOW_QUANTILE), high: weightedQuantile(levels, HIGH_QUANTILE), audiences };
}

/** Pur : à quel point un titre sort du registre (0 = dedans, 1 = d'un autre monde). */
export function registerGap(register: AccountRegister | null, title: TitleProfile): number {
  if (!register) return 0;
  let gap = 0;
  if (title.level != null) {
    const below = (register.low - LEVEL_MARGIN - title.level) / LEVEL_SPAN;
    const above = ((title.level - LEVEL_MARGIN - register.high) / LEVEL_SPAN) * ABOVE_SHARE;
    gap = Math.max(0, below, above) * (title.trust >= 1 ? 1 : 0.6);
  }
  let audience = 0;
  if (title.audience) {
    let fit = 0;
    for (const [a, share] of register.audiences) fit += share * audienceShare(a, title.audience);
    // Un compte partagé a deux publics : une petite part suffit à garder le sien.
    const own = register.audiences.get(title.audience) ?? 0;
    audience = own >= 0.12 ? 0 : Math.max(0, 1 - fit * 1.15);
  }
  return Math.min(1, Math.max(gap, audience));
}
