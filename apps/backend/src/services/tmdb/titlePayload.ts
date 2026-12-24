import { normalizeProviders, watchRegion } from "./providerNormalize";
import type { ProviderRef, RawWatchProvidersBlock } from "./providerNormalize";
import { neighborsOf } from "./titleNeighbors";
import type { RawRecommendations, TitleNeighbor } from "./titleNeighbors";
import type { RawTranslations } from "./titleTranslations";

/** La FORME d'une fiche TMDB : ce qu'on en stocke, et la fiche normalisée que lit le moteur. */

export interface NamedRef {
  id: number;
  name: string;
  /** Portrait TMDB d'une personne du casting (suggestions « Vos acteurs ») ; absent ailleurs. */
  profilePath?: string | null;
}

/**
 * Métadonnées normalisées d'un titre, prêtes pour l'extraction de facettes.
 * Les personnes/studios gardent leur NOM : c'est lui qui fabrique les raisons
 * lisibles de l'UI (« Réalisé par Denis Villeneuve »).
 */
export interface TitleMeta {
  mediaType: "movie" | "tv";
  tmdbId: number;
  title: string;
  genres: NamedRef[];
  keywords: NamedRef[];
  /// Films : job « Director » du crew. Séries : created_by.
  directors: NamedRef[];
  topCast: NamedRef[];
  studios: NamedRef[];
  networks: NamedRef[];
  year: number | null;
  /** Date de sortie (film) ou de première diffusion (série), « AAAA-MM-JJ ». */
  releaseDate?: string | null;
  originalLanguage: string | null;
  /** Pays d'origine ISO 3166-1 (films ET séries) — l'indice « animé » quand
   *  la langue ment (coproduction doublée en anglais). */
  originCountry: string[];
  runtimeMinutes: number | null;
  popularity: number | null;
  voteAverage: number | null;
  voteCount: number | null;
  posterPath: string | null;
  backdropPath: string | null;
  /** Plateformes de la région configurée — null = ligne d'AVANT la clé
   *  watch/providers (« inconnu »), [] = aucune offre incluse. */
  providers: ProviderRef[] | null;
  /** Voisins collaboratifs TMDB (ordre de la liste) — null ou absent = ligne
   *  d'avant la clé `recommendations`. */
  recommendations?: TitleNeighbor[] | null;
  /** La saga TMDB d'un film (`belongs_to_collection`) ; null = aucune (ou une série). */
  collection?: { id: number; name: string } | null;
  /** Titre pour adultes selon TMDB. */
  adult?: boolean;
  /** Séries : épisodes diffusés — le FORMAT (feuilleton-fleuve). */
  episodeCount?: number | null;
  /** Le titre par langue (« fr-FR » → « Le Prestige ») ; absent d'une fiche d'avant `translations`. */
  localTitles?: Readonly<Record<string, string>>;
}

export interface RawTmdbTitle {
  id: number;
  title?: string;
  name?: string;
  genres?: Array<{ id: number; name: string }>;
  keywords?: { keywords?: Array<{ id: number; name: string }>; results?: Array<{ id: number; name: string }> };
  credits?: {
    cast?: Array<{ id: number; name?: string; order?: number; profile_path?: string | null }>;
    crew?: Array<{ id: number; name?: string; job?: string }>;
  };
  created_by?: Array<{ id: number; name?: string }>;
  production_companies?: Array<{ id: number; name?: string }>;
  networks?: Array<{ id: number; name?: string }>;
  release_date?: string;
  first_air_date?: string;
  original_language?: string;
  origin_country?: string[];
  production_countries?: Array<{ iso_3166_1?: string }>;
  runtime?: number;
  episode_run_time?: number[];
  number_of_episodes?: number;
  popularity?: number;
  vote_average?: number;
  vote_count?: number;
  poster_path?: string | null;
  backdrop_path?: string | null;
  // Clé LITTÉRALE avec slash — c'est la forme de l'API TMDB.
  "watch/providers"?: RawWatchProvidersBlock;
  /** Réduit aux ids avant stockage (cf. titleNeighbors). */
  recommendations?: RawRecommendations;
  /** Film seulement : la saga dont il fait partie (déjà dans les fiches en cache). */
  belongs_to_collection?: { id: number; name?: string } | null;
  adult?: boolean;
  /** Réduit aux seuls titres avant stockage (cf. titleTranslations). */
  translations?: RawTranslations;
  localTitles?: Record<string, string>;
}

/** `origin_country` (films ET séries), sinon les pays de production. */
function originCountryOf(raw: RawTmdbTitle): string[] {
  if (raw.origin_country?.length) return raw.origin_country;
  return (raw.production_countries ?? []).map((c) => c.iso_3166_1 ?? "").filter(Boolean);
}

function named(refs: Array<{ id: number; name?: string }>): NamedRef[] {
  const seen = new Set<number>();
  const out: NamedRef[] = [];
  for (const r of refs) {
    if (seen.has(r.id)) continue;
    seen.add(r.id);
    out.push({ id: r.id, name: r.name ?? "" });
  }
  return out;
}

/** Rôles gardés d'un générique : les premiers, ceux qu'on reconnaît. */
const CAST_KEPT = 5;
type RawCredits = NonNullable<RawTmdbTitle["credits"]>;

function topCastOf(credits: RawCredits | undefined): NonNullable<RawCredits["cast"]> {
  return (credits?.cast ?? [])
    .slice()
    .sort((a, b) => (a.order ?? 99) - (b.order ?? 99))
    .slice(0, CAST_KEPT);
}

/** Pur : le générique réduit à ce qui se lit (premiers rôles, réalisation) — la moitié du poids d'une fiche. */
export function slimCredits(credits: RawCredits | undefined): RawCredits | undefined {
  if (!credits) return undefined;
  return { cast: topCastOf(credits), crew: (credits.crew ?? []).filter((c) => c.job === "Director") };
}

export function normalize(mediaType: "movie" | "tv", raw: RawTmdbTitle): TitleMeta {
  const date = raw.release_date || raw.first_air_date || "";
  const year = /^\d{4}/.test(date) ? Number(date.slice(0, 4)) : null;
  const directors =
    mediaType === "movie"
      ? (raw.credits?.crew ?? []).filter((c) => c.job === "Director")
      : (raw.created_by ?? []);
  const topCast = topCastOf(raw.credits);
  // `/movie/{id}` livre keywords.keywords, `/tv/{id}` livre keywords.results.
  const keywords = raw.keywords?.keywords ?? raw.keywords?.results ?? [];
  return {
    mediaType,
    tmdbId: raw.id,
    title: raw.title ?? raw.name ?? "",
    genres: raw.genres ?? [],
    keywords,
    directors: named(directors),
    topCast: named(topCast).map((p) => ({ ...p, profilePath: topCast.find((c) => c.id === p.id)?.profile_path ?? null })),
    studios: named(raw.production_companies ?? []),
    networks: named(raw.networks ?? []),
    year,
    releaseDate: date || null,
    originalLanguage: raw.original_language ?? null,
    originCountry: originCountryOf(raw),
    runtimeMinutes: raw.runtime ?? raw.episode_run_time?.[0] ?? null,
    popularity: raw.popularity ?? null,
    voteAverage: raw.vote_average ?? null,
    voteCount: raw.vote_count ?? null,
    posterPath: raw.poster_path ?? null,
    // Rétroactif : les fiches `/movie|tv/{id}` en cache portent déjà le champ.
    backdropPath: raw.backdrop_path ?? null,
    // Région résolue à la LECTURE : changer de région ne demande aucun refetch.
    providers: normalizeProviders(raw["watch/providers"], watchRegion()),
    recommendations: neighborsOf(raw.recommendations, mediaType),
    collection: raw.belongs_to_collection?.id
      ? { id: raw.belongs_to_collection.id, name: raw.belongs_to_collection.name ?? "" }
      : null,
    adult: raw.adult === true,
    // Rétroactif aussi : la fiche brute en cache porte déjà le champ.
    episodeCount: raw.number_of_episodes ?? null,
    ...(raw.localTitles ? { localTitles: raw.localTitles } : {}),
  };
}
