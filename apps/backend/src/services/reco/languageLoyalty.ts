/**
 * La FIDÉLITÉ à un cinéma : un compte qui ne regarde presque que des séries coréennes, des
 * animés japonais ou des comédies françaises a choisi un monde, pas seulement des histoires —
 * une même promesse racontée ailleurs lui parle moins. L'anglais ne compte pas comme un choix :
 * c'est le défaut des catalogues, et qui ne regarde que de l'anglais n'a refusé personne.
 */
export interface LanguageLoyalty {
  /** Langue d'origine dominante (« ko »). */
  language: string;
  /** Force du lien : 0 à LOYAL_FROM de ce qu'il aime, 1 quand tout en est. */
  strength: number;
}

/** Part d'une langue dans ce qu'il aime à partir de laquelle elle est un choix. */
const LOYAL_FROM = 0.65;
/** Titres aimés exigés : trois films français ne font pas une fidélité. */
const MIN_TITLES = 5;

export const LANGUAGE_PREFIX = "lang:";

export function languageOf(facetKeys: Iterable<string>): string | null {
  for (const key of facetKeys) if (key.startsWith(LANGUAGE_PREFIX)) return key.slice(LANGUAGE_PREFIX.length);
  return null;
}

/** Pur : la fidélité d'un compte d'après ses titres aimés (langue d'origine et poids) ; `null` s'il n'en a pas. */
export function languageLoyalty(loved: ReadonlyArray<{ language: string | null; weight: number }>): LanguageLoyalty | null {
  const known = loved.filter((l) => l.language && l.weight > 0);
  if (known.length < MIN_TITLES) return null;
  const shares = new Map<string, number>();
  let total = 0;
  for (const { language, weight } of known) {
    shares.set(language!, (shares.get(language!) ?? 0) + weight);
    total += weight;
  }
  const [language, weight] = [...shares].sort((a, b) => b[1] - a[1])[0];
  const share = weight / total;
  if (language === "en" || share <= LOYAL_FROM) return null;
  return { language, strength: (share - LOYAL_FROM) / (1 - LOYAL_FROM) };
}

/** Pur : à quel point un titre sort du cinéma auquel le compte est fidèle (0..1) ; langue inconnue : 0. */
export function foreignness(loyalty: LanguageLoyalty | null | undefined, facetKeys: Iterable<string>): number {
  if (!loyalty) return 0;
  const language = languageOf(facetKeys);
  return language && language !== loyalty.language ? loyalty.strength : 0;
}

/** Titres aimés exigés pour dire qu'un compte ne regarde pas d'animation. */
const ANIMATION_MIN_TITLES = 8;
const ANIMATION_MAX_SHARE = 0.03;
/** Une série animée pour adultes n'est pas d'une autre langue, seulement d'une autre forme :
 *  elle garde sa chance dans « Pour vous », elle ne remplit pas une rangée. */
export const ANIMATION_FOREIGNNESS = 0.5;

/** Pur : le compte ne regarde-t-il jamais d'animation ? Assez de titres aimés, et (presque) aucun n'en est. */
export function shunsAnimation(loved: ReadonlyArray<{ animated: boolean; weight: number }>): boolean {
  const known = loved.filter((l) => l.weight > 0);
  if (known.length < ANIMATION_MIN_TITLES) return false;
  const total = known.reduce((s, l) => s + l.weight, 0);
  return known.reduce((s, l) => s + (l.animated ? l.weight : 0), 0) / total <= ANIMATION_MAX_SHARE;
}
