/* ------------------------------------------------------------------ */
/*  Watch Providers — filtre bibliothèque via Jellyseerr discover      */
/*  Warm par plateforme à la demande (pas toutes au démarrage)         */
/*  Si Seer pas installé → retourne {} (fallback Studios côté client)  */
/*  GET /watch-providers : l'annuaire TMDB de la région (id, nom, logo)*/
/* ------------------------------------------------------------------ */

import type { FastifyInstance, FastifyRequest, FastifyReply } from "fastify";
import { z } from "zod";
import { requireAuth, type JellyfinUser } from "../middleware/auth";
import { getJellyfinUrl, getJellyfinApiKey } from "../services/configStore";
import { getSeerrConfig } from "../services/seerConfig";
import { getWatchProviderDirectory } from "../services/tmdb/providerDirectory";
import { getSeasonEpisodes } from "../services/tmdb/seasonEpisodes";
import { jellyfinAuthHeaders } from "../services/jellyfinAuth";
import { fetchSeerrVideos } from "../services/trailers/titleVideos";
import { titleAllowedFor } from "../services/reco/recoRights";
import { forLog } from "../utils/logSafe";

// Cache par plateforme : "movies-8" → Set<tmdbId>
const discoverCache = new Map<string, Set<number>>();
const warmingPlatforms = new Set<number>();

/** Charge les TMDB IDs d'UNE plateforme (movies + tv) */
async function warmPlatform(seerr: { url: string; apiKey: string }, platformId: number): Promise<void> {
  if (warmingPlatforms.has(platformId)) return;
  warmingPlatforms.add(platformId);

  const start = Date.now();
  try {
    const [movies, tv] = await Promise.all([
      fetchDiscoverIds(seerr, platformId, "movies"),
      fetchDiscoverIds(seerr, platformId, "tv"),
    ]);
    discoverCache.set(`movies-${platformId}`, movies);
    discoverCache.set(`tv-${platformId}`, tv);
    console.log(`[TMDB] Platform ${forLog(platformId)}: ${movies.size} movies + ${tv.size} TV (${((Date.now() - start) / 1000).toFixed(1)}s)`);
  } catch (err) {
    console.warn("[TMDB] Failed platform %s:", forLog(platformId), err);
  }
  warmingPlatforms.delete(platformId);
}

async function fetchDiscoverIds(
  seerr: { url: string; apiKey: string },
  platformId: number,
  mediaType: "movies" | "tv",
): Promise<Set<number>> {
  const ids = new Set<number>();
  const first = await fetch(
    `${seerr.url}/api/v1/discover/${mediaType}?watchProviders=${platformId}&watchRegion=FR&page=1`,
    { headers: { "X-Api-Key": seerr.apiKey }, signal: AbortSignal.timeout(15_000) },
  ).then((r) => (r.ok ? (r.json() as Promise<{ totalPages: number; results: Array<{ id: number }> }>) : null))
    .catch(() => null);

  if (!first) return ids;
  for (const r of first.results) ids.add(r.id);
  const totalPages = Math.min(first.totalPages, 500);

  for (let page = 2; page <= totalPages; page += 20) {
    const batch = Array.from({ length: Math.min(20, totalPages - page + 1) }, (_, i) => page + i);
    const results = await Promise.allSettled(
      batch.map((p) =>
        fetch(
          `${seerr.url}/api/v1/discover/${mediaType}?watchProviders=${platformId}&watchRegion=FR&page=${p}`,
          { headers: { "X-Api-Key": seerr.apiKey }, signal: AbortSignal.timeout(15_000) },
        ).then((r) => (r.ok ? r.json() : { results: [] })),
      ),
    );
    for (const r of results) {
      if (r.status === "fulfilled") {
        for (const item of (r.value as { results: Array<{ id: number }> }).results) {
          ids.add(item.id);
        }
      }
    }
  }
  return ids;
}

function isPlatformCached(platformId: number): boolean {
  return discoverCache.has(`movies-${platformId}`) && discoverCache.has(`tv-${platformId}`);
}

/** Le corps de `/check-platform` : des nombres, rien d'autre — `platformId`
 *  part dans l'URL de Seerr, sous sa clé. Mal formé : la réponse vide d'avant.
 *  Liste BORNÉE (GHSA-mrhx-c7xc-m3w5 : zod 3 accumule une erreur par élément
 *  refusé) ; large, car le client envoie toute la bibliothèque chargée. */
const checkPlatformSchema = z.object({
  tmdbIds: z.array(z.object({ tmdbId: z.number().int(), mediaType: z.enum(["movie", "tv"]) })).max(50_000),
  platformId: z.number().int().positive(),
});

/** Un identifiant TMDB : des chiffres seuls (il part dans une URL sous la clé d'administration). */
const TMDB_ID = /^\d{1,10}$/;

export async function tmdbRoutes(app: FastifyInstance) {
  app.addHook("preHandler", requireAuth);

  app.post("/check-platform", async (request: FastifyRequest, _reply: FastifyReply) => {
    const parsed = checkPlatformSchema.safeParse(request.body);
    if (!parsed.success) return { matchingIds: [], cacheReady: false };
    const body = parsed.data;

    const seerr = getSeerrConfig();
    const cached = isPlatformCached(body.platformId);

    // Si pas en cache : warm cette plateforme spécifique (non-bloquant pour la première fois)
    if (!cached && seerr && !warmingPlatforms.has(body.platformId)) {
      // ATTENDRE le warm de cette plateforme seulement (pas toutes)
      await warmPlatform(seerr, body.platformId);
    }

    const movieIds = discoverCache.get(`movies-${body.platformId}`) ?? new Set<number>();
    const tvIds = discoverCache.get(`tv-${body.platformId}`) ?? new Set<number>();

    const matchingIds = body.tmdbIds
      .filter((item) => {
        const set = item.mediaType === "movie" ? movieIds : tvIds;
        return set.has(item.tmdbId);
      })
      .map((item) => item.tmdbId);

    return { matchingIds, cacheReady: isPlatformCached(body.platformId) };
  });

  /**
   * GET /api/tmdb/watch-providers
   *   → { region, providers: [{ id, name, logoPath }], logos: { [id]: logoPath } }
   * L'annuaire COMPLET des plateformes de la région configurée, dérivé de la
   * liste mondiale persistée, et la carte des logos (région + familles connues,
   * même hors région) — la source du menu Filtres. Sans clé TMDB : vide.
   */
  app.get("/watch-providers", async () => getWatchProviderDirectory());

  /**
   * GET /api/tmdb/tv/:tmdbId/season/:seasonNumber/episodes
   * → { tmdbId, seasonNumber, episodes: [{ episodeNumber, voteAverage, voteCount }] }
   * Les notes TMDB des épisodes d'une saison (mémoire + disque, un jour de
   * fraîcheur, copie périmée servie si TMDB ne répond pas). Sans clé TMDB ou
   * saison inconnue : liste vide, jamais d'erreur.
   */
  app.get("/tv/:tmdbId/season/:seasonNumber/episodes", async (request: FastifyRequest, reply: FastifyReply) => {
    const params = request.params as { tmdbId?: string; seasonNumber?: string };
    const tmdbId = Number(params.tmdbId);
    const seasonNumber = Number(params.seasonNumber);
    if (!Number.isInteger(tmdbId) || tmdbId <= 0 || !Number.isInteger(seasonNumber) || seasonNumber < 0) {
      return reply.status(400).send({ message: "tmdbId and seasonNumber must be integers" });
    }
    const season = await getSeasonEpisodes(tmdbId, seasonNumber);
    return season ?? { tmdbId, seasonNumber, episodes: [] };
  });

  /**
   * GET /api/tmdb/resolve?tmdbId=123&mediaType=movie
   * → { jellyfinId: "xxx", remoteTrailers: [{ Url, Name }] }
   * remoteTrailers : RemoteTrailers Jellyfin de l'item résolu (consommé par le
   * plugin Seer pour fusionner avec les vidéos TMDB, comme MediaDetail).
   */
  app.get("/resolve", async (request: FastifyRequest, _reply: FastifyReply) => {
    const { tmdbId, mediaType } = request.query as { tmdbId?: string; mediaType?: string };
    if (!tmdbId || !mediaType || !TMDB_ID.test(tmdbId)) return { jellyfinId: null, remoteTrailers: [] };

    const jellyfinUrl = getJellyfinUrl();
    const apiKey = getJellyfinApiKey();
    if (!jellyfinUrl || !apiKey) return { jellyfinId: null, remoteTrailers: [] };

    type ResolvedItem = {
      Id: string; Name?: string; Type?: string;
      ProviderIds?: Record<string, string>; ImageTags?: Record<string, string>;
      RemoteTrailers?: Array<{ Url?: string; Name?: string }>;
    };
    const toResult = (match: ResolvedItem) => ({
      jellyfinId: match.Id,
      remoteTrailers: (match.RemoteTrailers ?? []).filter((t) => t.Url),
    });

    // Le type relu, jamais la chaîne du client : elle ne va pas telle quelle au journal.
    const kind = mediaType === "movie" ? "movie" : "tv";
    const itemTypes = kind === "movie" ? "Movie" : "Series";
    try {
      const fields = "ProviderIds,ImageTags,BackdropImageTags,RemoteTrailers";
      // Au nom du COMPTE : Jellyfin applique alors ses droits (note maximale,
      // étiquettes, bibliothèques) — un titre interdit n'a pas d'id à rendre
      // (docs/DROITS-UTILISATEURS.md § 5). Un `userId` reste indispensable :
      // sans lui, un titre ajouté depuis le démarrage passait pour absent.
      const viewer = (request as FastifyRequest & { user?: JellyfinUser }).user?.userId;
      if (!viewer) return { jellyfinId: null, remoteTrailers: [] };
      const userParam = `&userId=${encodeURIComponent(viewer)}`;

      // Stratégie 1 : AnyProviderIdEquals + filtre exact côté serveur
      const res = await fetch(
        `${jellyfinUrl}/Items?AnyProviderIdEquals=tmdb.${tmdbId}&IncludeItemTypes=${itemTypes}&Recursive=true&Limit=100&Fields=${fields}${userParam}`,
        { headers: jellyfinAuthHeaders(apiKey), signal: AbortSignal.timeout(8_000) },
      );
      if (res.ok) {
        const data = (await res.json()) as { Items?: ResolvedItem[] };
        const match = data.Items?.find((item) => item.ProviderIds?.Tmdb === String(tmdbId));
        if (match) {
          console.log(`[TMDB] Resolved ${kind} tmdb:${tmdbId} → ${match.Id} "${match.Name}" (Type=${match.Type}, hasImages=${!!match.ImageTags?.Primary})`);
          return toResult(match);
        }
      }

      // Stratégie 2 : Fallback — scan complet
      const allRes = await fetch(
        `${jellyfinUrl}/Items?IncludeItemTypes=${itemTypes}&Recursive=true&Limit=10000&Fields=${fields}${userParam}`,
        { headers: jellyfinAuthHeaders(apiKey), signal: AbortSignal.timeout(15_000) },
      );
      if (allRes.ok) {
        const allData = (await allRes.json()) as { Items?: ResolvedItem[] };
        const match = allData.Items?.find((item) => item.ProviderIds?.Tmdb === String(tmdbId));
        if (match) {
          console.log(`[TMDB] Resolved (fallback) ${kind} tmdb:${tmdbId} → ${match.Id} "${match.Name}" (Type=${match.Type}, hasImages=${!!match.ImageTags?.Primary})`);
          return toResult(match);
        }
      }

      return { jellyfinId: null, remoteTrailers: [] };
    } catch {
      return { jellyfinId: null, remoteTrailers: [] };
    }
  });

  /**
   * GET /api/tmdb/trailers?tmdbId=123&mediaType=movie|tv
   * → { videos: [{ key, name, type, site, lang?, url }] }
   *
   * Source : Jellyseerr (plugin seer) qui proxifie TMDB. Renvoie la liste
   * COMPLÈTE des vidéos liées (trailers + teasers, toutes saisons agrégées au
   * niveau show), plus riche que les RemoteTrailers importés par Jellyfin.
   * Dégradation propre : Seerr absent / erreur → { videos: [] } (le client
   * retombe sur les RemoteTrailers Jellyfin).
   */
  app.get("/trailers", async (request: FastifyRequest, _reply: FastifyReply) => {
    const { tmdbId, mediaType } = request.query as { tmdbId?: string; mediaType?: string };
    if (!tmdbId || (mediaType !== "movie" && mediaType !== "tv")) return { videos: [] };
    // Les bandes-annonces d'un titre que les droits du compte lui cachent : aucune (§ 5).
    const viewer = (request as FastifyRequest & { user?: JellyfinUser }).user?.userId ?? "";
    const id = Number(tmdbId);
    if (!Number.isInteger(id) || !(await titleAllowedFor(viewer, { mediaType, tmdbId: id }))) return { videos: [] };
    return { videos: (await fetchSeerrVideos(tmdbId, mediaType)) ?? [] };
  });
}
