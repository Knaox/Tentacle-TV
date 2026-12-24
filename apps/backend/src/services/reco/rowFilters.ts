import type { PoolEntry } from "./generationJob";
import { REGISTER_MIN_LOVED, registerCount } from "./lovedTaste";
import type { LovedPerson } from "./lovedTaste";
import { knowledgeOf } from "./knowledge/titleKnowledge";
import { UNIVERSE_FACET, contentWorldOf } from "./universes";

/**
 * Les FILTRES des rangées tirées du pool : graines distinctives, remplissage,
 * franchises. Purs ; rowBuilder les applique.
 */
/** Au-delà, une graine est un carrefour de franchise : pas de « Parce que… » à son nom. */
export const SEED_FRANCHISE_MAX = 0.5;
/** Titres d'une franchise au plus dans une rangée « Parce que… ». */
export const BECAUSE_FRANCHISE_MAX = 3;

export function isFranchiseEntry(e: PoolEntry): boolean {
  return e.candidate.facets.some((f) => f.key === UNIVERSE_FACET.franchise);
}

/** Au-delà, un titre est trop loin sous la barre du compte pour remplir une rangée. */
const FILL_QUALITY_GAP_MAX = 0.35;

/** Proximité aux goûts sous laquelle un titre ne remplit rien : une rangée plus courte vaut
 *  mieux que des titres que le compte ne verra jamais. Un vieux pool, sans proximité : tous. */
export const FILL_MIN_RELEVANCE = 0.15;
/** Hors du registre du compte (exigence, public) au-delà : pas un remplissage. */
const FILL_MISFIT_MAX = 0.5;
/** D'un autre cinéma que celui auquel il est nettement fidèle : sa place se gagne dans « Pour
 *  vous », à la force de la parenté ; elle ne se remplit pas. */
const FILL_FOREIGN_MAX = 0.5;

/** Une rangée ne se remplit pas de ce qui déçoit le compte (sous sa barre, univers ou thème
 *  évité, hors de son registre ou de son cinéma) ni de ce qui ne lui ressemble pas. */
export function worthFilling(e: PoolEntry): boolean {
  const b = e.breakdown;
  return (b.qualityGap ?? 0) < FILL_QUALITY_GAP_MAX && (b.aversion ?? 0) < 0.5 && inAccountRegister(e) && (b.relevance ?? 1) >= FILL_MIN_RELEVANCE;
}

/** Le titre est-il du registre et du cinéma du compte ? Un vieux pool ne le dit pas : oui. */
export function inAccountRegister(e: PoolEntry): boolean {
  return (e.breakdown.misfit ?? 0) < FILL_MISFIT_MAX && (e.breakdown.foreign ?? 0) < FILL_FOREIGN_MAX;
}

/** Proximité aux goûts exigée d'un parent de graine (réglée au banc, cf. passe 5). */
export const KIN_MIN_RELEVANCE = 0.1;
/** Les titres aimés que cite la raison « similarTo » (cf. recoWhy) : les deux premiers. */
export const KIN_CITED = 2;
/** Parenté à la graine qui se passe d'être parmi les deux premiers : un compte qui a trois
 *  titres proches n'en garde pas moins le troisième — la rangée le met en tête de la raison. */
export const KIN_STRONG_SIMILARITY = 0.5;
/** Hors du registre du compte au-delà : la énième suite d'une saga n'est pas ce qu'on conseille à qui a aimé son modèle. */
const KIN_MISFIT_MAX = 0.3;
/** Parenté minimale au titre de la graine (cf. knowledge/kinship, sans son poids) — mesurée au
 *  banc : un parent cité est au-dessus de 0,6, une même promesse entre 0,3 et 0,6, un
 *  voisin de genre seul sous 0,2. */
export const KIN_MIN_SIMILARITY = 0.35;

/** Pur : la parenté du titre à la graine d'une rangée « Parce que vous avez aimé… » (0 = non citée). */
function kinshipTo(e: PoolEntry, seedKey: string): number {
  return e.breakdown.topAnchors?.find((a) => a.key === seedKey)?.similarity ?? 0;
}

/** Pur : les plus proches de CETTE graine d'abord — la promesse du titre de la rangée —,
 *  trois titres d'une même franchise au plus. */
export function closestKin(related: readonly PoolEntry[], seedKey: string, max: number): PoolEntry[] {
  let franchiseLeft = BECAUSE_FRANCHISE_MAX;
  return related
    .filter((e) => !isFranchiseEntry(e) || franchiseLeft-- > 0)
    .sort((a, b) => kinshipTo(b, seedKey) - kinshipTo(a, seedKey))
    .slice(0, max);
}

/** Pur : un titre d'animation (animé japonais compris), d'après ses facettes (cf. contentWorldOf). */
export function isAnimated(keys: Iterable<string>): boolean {
  return contentWorldOf(keys) !== "live";
}

/**
 * Un VRAI parent de la graine : elle est parmi les titres aimés qui portent le
 * plus son score, il lui est apparenté (cf. knowledge/kinship), il plaît au compte, il
 * ne déçoit pas, et il est du même monde (animé, animation, prises de vues
 * réelles). Être recommandé par TMDB ne suffit pas.
 */
export function isRealKin(e: PoolEntry, seed: { key: string; universes?: string[]; animated?: boolean }): boolean {
  const cited = (e.breakdown.topAnchors ?? []).filter((a) => a.liked !== false && a.title.trim());
  const rank = cited.findIndex((a) => a.key === seed.key);
  if (rank < 0 || (cited[rank].similarity ?? 1) < (rank < KIN_CITED ? KIN_MIN_SIMILARITY : KIN_STRONG_SIMILARITY)) return false;
  if ((e.breakdown.relevance ?? 0) < KIN_MIN_RELEVANCE || (e.breakdown.misfit ?? 0) >= KIN_MISFIT_MAX || !worthFilling(e)) return false;
  const keys = e.candidate.facets.map((f) => f.key);
  // Ni mots-clés ni savoir : la parenté ne tient qu'aux genres, elle ne se prouve pas.
  if (!keys.some((k) => k.startsWith("kw:")) && !knowledgeOf(e.candidate.key)) return false;
  if (seed.animated !== undefined && seed.animated !== isAnimated(keys)) return false;
  if (!seed.universes) return true;
  return seed.universes.includes(UNIVERSE_FACET.anime) === keys.includes(UNIVERSE_FACET.anime);
}

/** Un titre d'une personne adorée, dans SON registre (cf. registerCount) ; vieux pool : tous. */
export function inPersonRegister(e: PoolEntry, facet: string, person?: Pick<LovedPerson, "key" | "count" | "genres">): boolean {
  const keys = e.candidate.facets.map((f) => f.key);
  if (!keys.includes(facet)) return false;
  return !person?.genres || registerCount(person, keys) >= REGISTER_MIN_LOVED;
}

/** Votes TMDB sous lesquels une note ne dit rien : un tel titre ne remplit aucune rangée. */
export const ROW_MIN_VOTES = 50;

/**
 * Pur : le titre a une note qui dit quelque chose — noté, et par au moins
 * cinquante votants. Votes inconnus : seul un titre de la bibliothèque passe
 * (noté par Jellyfin, sans fiche TMDB) ; un titre obscur hors bibliothèque, jamais.
 */
export function hasEvidence(e: PoolEntry): boolean {
  const c = e.candidate;
  if (!((c.voteAverage ?? 0) > 0)) return false;
  return c.voteCount == null ? !!c.jellyfinItemId : c.voteCount >= ROW_MIN_VOTES;
}

/** Titres d'une même saga TMDB au plus dans une rangée. */
export const COLLECTION_MAX_PER_ROW = 2;

/**
 * Pur : au plus deux titres d'une même saga (quatre Harry Potter ne font pas
 * une rangée) — sauf une saga que le compte SUIT (son profil la porte) : un fan
 * de Marvel reçoit du Marvel.
 */
export function capPerCollection(
  entries: readonly PoolEntry[],
  followed: Readonly<Record<string, number>> = {},
  max = COLLECTION_MAX_PER_ROW
): PoolEntry[] {
  const seen = new Map<string, number>();
  return entries.filter((e) => {
    const saga = e.candidate.facets.find((f) => f.key.startsWith("collection:"))?.key;
    if (!saga || (followed[saga] ?? 0) > 0) return true;
    const n = seen.get(saga) ?? 0;
    seen.set(saga, n + 1);
    return n < max;
  });
}
