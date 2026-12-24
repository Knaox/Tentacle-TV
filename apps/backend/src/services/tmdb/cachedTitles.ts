import { getPrisma } from "../db";
import { watchRegion } from "./providerNormalize";
import type { RawTmdbTitle } from "./titlePayload";

/**
 * La lecture groupée des fiches TMDB en cache, RÉDUITE par SQLite aux champs que le
 * moteur lit. Une fiche stockée pèse une cinquantaine de Ko — générique complet,
 * plateformes du monde entier — et une génération en lit plusieurs milliers : les
 * charger entières montait la mémoire du serveur de plus d'un giga pour n'en garder
 * qu'un cinquantième. Ici seul l'utile sort de la base.
 */
export interface CachedTitleRow {
  mediaType: "movie" | "tv";
  tmdbId: number;
  /** Millisecondes UTC. */
  expiresAt: number;
  raw: RawTmdbTitle;
}

/** Champs copiés tels quels ; une clé absente de la fiche le reste (elle dit son âge). */
const PLAIN_FIELDS = [
  "id", "title", "name", "genres", "keywords", "created_by", "production_companies", "networks", "release_date", "first_air_date",
  "original_language", "origin_country", "production_countries", "runtime", "episode_run_time", "number_of_episodes", "popularity",
  "vote_average", "vote_count", "poster_path", "backdrop_path", "recommendations", "belongs_to_collection", "adult", "localTitles",
] as const;

const CHUNK = 500;

const PLAIN_SQL = PLAIN_FIELDS.map((f) => `'${f}', p.payload -> '$.${f}'`).join(", ");

/** Le `payload` réduit : les champs simples, les cinq premiers rôles, la réalisation, UNE région
 *  de plateformes. `json(…)` autour des sous-requêtes : sans lui, selon la version de SQLite, la
 *  liste reviendrait en texte. Constant : le chemin de la région et les identités passent en paramètres. */
const SLIM_SQL = `SELECT p."mediaType" AS "mediaType", p."tmdbId" AS "tmdbId", p."expiresAt" AS "expiresAt", json_object(${PLAIN_SQL},
    'cast', json((SELECT json_group_array(json_object('id', c.value ->> 'id', 'name', c.value ->> 'name', 'order', c.value ->> 'order', 'profile_path', c.value ->> 'profile_path'))
             FROM (SELECT value FROM json_each(p.payload, '$.credits.cast') ORDER BY coalesce(value ->> 'order', 99), key LIMIT 5) c)),
    'crew', json((SELECT json_group_array(json_object('id', c.value ->> 'id', 'name', c.value ->> 'name', 'job', 'Director'))
             FROM json_each(p.payload, '$.credits.crew') c WHERE c.value ->> 'job' = 'Director')),
    'hasProviders', json_type(p.payload, '$."watch/providers"') IS NOT NULL,
    'offers', p.payload -> ?) AS slim
  FROM json_each(?) w JOIN "tmdb_meta_cache" p ON p."mediaType" = w.value ->> 0 AND p."tmdbId" = w.value ->> 1
  WHERE json_valid(p.payload)`;

interface SlimRow {
  mediaType: string;
  tmdbId: number | bigint;
  expiresAt: number | bigint;
  slim: string;
}

type SlimPayload = Record<string, unknown> & {
  cast: NonNullable<NonNullable<RawTmdbTitle["credits"]>["cast"]>;
  crew: NonNullable<NonNullable<RawTmdbTitle["credits"]>["crew"]>;
  hasProviders: number;
  offers: Record<string, never> | null;
};

/** Pur : la fiche brute telle que `normalize` l'attend, reconstruite de sa forme réduite. */
export function rawOfSlim(slim: SlimPayload, region: string): RawTmdbTitle {
  const { cast, crew, hasProviders, offers, ...plain } = slim;
  // Une clé absente de la fiche vaut `null` ici : elle redevient absente (« fiche d'avant »).
  const raw = Object.fromEntries(Object.entries(plain).filter(([, v]) => v !== null)) as unknown as RawTmdbTitle;
  raw.credits = { cast, crew };
  if (hasProviders) raw["watch/providers"] = { results: offers ? { [region]: offers } : {} };
  return raw;
}

/** Les fiches en cache de ces titres (périmées comprises : `expiresAt` le dit) ; absentes ou illisibles : rien. */
export async function readCachedTitles(refs: ReadonlyArray<{ mediaType: string; tmdbId: number }>): Promise<CachedTitleRow[]> {
  const region = watchRegion();
  const out: CachedTitleRow[] = [];
  for (let i = 0; i < refs.length; i += CHUNK) {
    const wanted = JSON.stringify(refs.slice(i, i + CHUNK).map((r) => [r.mediaType, r.tmdbId]));
    const rows = await getPrisma().$queryRawUnsafe<SlimRow[]>(`${SLIM_SQL}`, `$."watch/providers".results."${region}"`, wanted);
    for (const row of rows) {
      out.push({
        mediaType: row.mediaType as "movie" | "tv",
        tmdbId: Number(row.tmdbId),
        expiresAt: Number(row.expiresAt),
        raw: rawOfSlim(JSON.parse(row.slim) as SlimPayload, region),
      });
    }
  }
  return out;
}
