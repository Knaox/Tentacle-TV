/**
 * Octave — les règles PURES des suggestions (lecture continue, Enrichir) : l'identité d'un titre quelle que soit
 * sa parution, ce que pèse un candidat, et le tirage — au hasard selon les poids, jamais deux fois le même titre,
 * jamais trop d'un même artiste. Aucune lecture : des candidats en entrée, des candidats en sortie.
 */

/** Ce qui rend un candidat probable. Plusieurs raisons s'ajoutent (un titre aimé d'un artiste de la file). */
export const WEIGHTS = {
  /** Un titre d'un artiste de la file, pour la graine la plus récente (les plus anciennes pèsent moins). */
  seedArtist: 3,
  /** Un titre d'un genre des dernières graines. */
  seedGenre: 2,
  /** Un titre aimé du compte. */
  favorite: 1.5,
  /** Un titre parmi ses plus écoutés. */
  mostPlayed: 1,
  /** Un titre écouté récemment. */
  recent: 0.5,
  /** Un titre d'un artiste qui compte pour lui (`rankArtists`). */
  tasteArtist: 1,
  /** N'importe quel titre de la bibliothèque : de quoi ne jamais s'arrêter. */
  filler: 0.15,
} as const;

/** La part des titres d'extension dans un lot, quand un fournisseur en donne (deux sur cinq). */
export const EXTERNAL_SHARE = 0.4;

export interface Candidate<T> {
  item: T;
  /** Ce qui le distingue d'un autre candidat (la clé du titre). */
  key: string;
  /** Titre + premier artiste normalisés (`trackIdentity`) : deux parutions du même titre n'en font qu'un. */
  identity: string;
  /** L'artiste principal (identifiant ou nom normalisé) ; `null` : inconnu. */
  artist: string | null;
  album: string | null;
  weight: number;
}

const COMBINING = /[̀-ͯ]/g;

function fold(text: string): string {
  return text.normalize("NFKD").replace(COMBINING, "").toLowerCase();
}

/**
 * L'identité d'un titre : son nom sans ce qui dit une parution (« (Remastered 2011) », « [Live] », « - Radio
 * Edit ») et son premier artiste, sans casse, accents ni ponctuation. Sert à ne pas proposer une autre parution
 * d'un titre de la file, ni le même titre par la bibliothèque ET par une extension.
 */
export function trackIdentity(title: string, artist: string | null | undefined): string {
  const name = fold(title)
    .replace(/\([^)]*\)|\[[^\]]*\]/g, " ")
    .replace(/\s[-–—]\s.*\b(remaster(ed)?|version|edit|mix|mono|stereo|live|bonus)\b.*$/, " ")
    .replace(/[^\p{L}\p{N}]+/gu, " ")
    .trim();
  const by = fold(artist ?? "")
    .replace(/[^\p{L}\p{N}]+/gu, " ")
    .trim();
  // Un titre qui n'est QUE des parenthèses (« (Interlude) ») garde son nom entier.
  const kept = name.length > 0 ? name : fold(title).replace(/[^\p{L}\p{N}]+/gu, " ").trim();
  return `${kept}|${by}`;
}

/** Les poids de plusieurs raisons s'ajoutent ; un candidat vu deux fois n'est gardé qu'une. */
export function mergeCandidates<T>(lists: readonly (readonly Candidate<T>[])[]): Candidate<T>[] {
  const byKey = new Map<string, Candidate<T>>();
  for (const list of lists) {
    for (const candidate of list) {
      const known = byKey.get(candidate.key);
      if (known) known.weight += candidate.weight;
      else byKey.set(candidate.key, { ...candidate });
    }
  }
  return [...byKey.values()];
}

export interface Exclusions {
  keys: ReadonlySet<string>;
  identities: ReadonlySet<string>;
}

export function isExcluded<T>(candidate: Candidate<T>, exclusions: Exclusions): boolean {
  return exclusions.keys.has(candidate.key) || exclusions.identities.has(candidate.identity);
}

/** Au plus par artiste dans un lot : deux sur cinq, jamais moins d'un. */
export function artistCap(count: number): number {
  return Math.max(1, Math.ceil(count * 0.4));
}

/**
 * Le tirage : `count` candidats au hasard SELON LEUR POIDS (Efraimidis-Spirakis : le plus grand `aléa^(1/poids)`
 * d'abord), sans titre exclu, sans deux fois la même identité, au plus `artistCap` par artiste — puis rangés pour
 * que deux titres du même artiste ou du même album ne se suivent pas quand c'est possible. `random` rend [0, 1[.
 */
export function drawCandidates<T>(candidates: readonly Candidate<T>[], count: number, exclusions: Exclusions, random: () => number = Math.random): Candidate<T>[] {
  if (count <= 0) return [];
  const ranked = candidates
    .filter((c) => c.weight > 0 && !isExcluded(c, exclusions))
    .map((c) => ({ c, score: Math.pow(Math.max(random(), Number.MIN_VALUE), 1 / c.weight) }))
    .sort((a, b) => b.score - a.score || a.c.key.localeCompare(b.c.key));
  const cap = artistCap(count);
  const perArtist = new Map<string, number>();
  const identities = new Set<string>();
  const picked: Candidate<T>[] = [];
  const passed: Candidate<T>[] = [];
  for (const { c } of ranked) {
    if (picked.length >= count) break;
    if (identities.has(c.identity)) continue;
    if (c.artist !== null && (perArtist.get(c.artist) ?? 0) >= cap) {
      passed.push(c);
      continue;
    }
    identities.add(c.identity);
    if (c.artist !== null) perArtist.set(c.artist, (perArtist.get(c.artist) ?? 0) + 1);
    picked.push(c);
  }
  // Une bibliothèque d'un seul artiste : mieux vaut ses titres que le silence.
  for (const c of passed) {
    if (picked.length >= count) break;
    if (identities.has(c.identity)) continue;
    identities.add(c.identity);
    picked.push(c);
  }
  return spread(picked);
}

/** Range un lot pour que deux titres du même artiste (ou du même album) ne se suivent pas, si un autre ordre existe. */
export function spread<T>(picked: readonly Candidate<T>[]): Candidate<T>[] {
  const rest = [...picked];
  const out: Candidate<T>[] = [];
  while (rest.length > 0) {
    const last = out[out.length - 1];
    const clash = (c: Candidate<T>) => last !== undefined && ((c.artist !== null && c.artist === last.artist) || (c.album !== null && c.album === last.album));
    const index = rest.findIndex((c) => !clash(c));
    out.push(...rest.splice(index === -1 ? 0 : index, 1));
  }
  return out;
}

/**
 * Mêle les titres de la bibliothèque et ceux d'une extension dans un lot de `count` : `EXTERNAL_SHARE` de titres
 * d'extension au plus, davantage seulement si la bibliothèque n'a pas de quoi finir le lot ; ils sont répartis
 * dans le lot (jamais tous à la fin). Sans titre d'extension : la bibliothèque seule.
 */
export function mixSources<T>(library: readonly T[], external: readonly T[], count: number): T[] {
  const wantedExternal = Math.min(external.length, Math.max(Math.round(count * EXTERNAL_SHARE), count - library.length));
  const fromLibrary = library.slice(0, count - wantedExternal);
  const fromExternal = external.slice(0, Math.min(external.length, count - fromLibrary.length));
  if (fromExternal.length === 0) return fromLibrary;
  const total = fromLibrary.length + fromExternal.length;
  const out: T[] = [];
  let lib = 0;
  let ext = 0;
  for (let i = 0; i < total; i++) {
    // Les titres d'extension aux places régulières du lot : 2 sur 5 → le troisième et le cinquième.
    const dueExternal = Math.floor(((i + 1) * fromExternal.length) / total) > ext;
    if ((dueExternal && ext < fromExternal.length) || lib >= fromLibrary.length) out.push(fromExternal[ext++] as T);
    else out.push(fromLibrary[lib++] as T);
  }
  return out;
}

/** Le poids d'une graine d'après son rang : la plus récente (la dernière) pèse 1, la plus ancienne 0,4. */
export function seedRecency(index: number, total: number): number {
  if (total <= 1) return 1;
  return 0.4 + (0.6 * index) / (total - 1);
}
