import { useEffect, useMemo, useRef, useState } from "react";
import { useTentacleConfig } from "@tentacle-tv/api-client";
import { PLATFORMS } from "@tentacle-tv/shared";
import type { MediaItem } from "@tentacle-tv/shared";

// Les plateformes viennent de la constante partagée (familles d'ids TMDB,
// ids principaux corrigés) ; ré-exportées pour les menus de la bibliothèque.
export { PLATFORMS };

/** Le cache serveur des plateformes se remplit encore : réessayer après. */
const RETRY_MS = 5000;

interface TmdbTitle {
  tmdbId: number;
  mediaType: "movie" | "tv";
}

interface CheckResult {
  matchingIds: number[];
  cacheReady?: boolean;
}

/** Les titres qui portent un identifiant TMDB, une fois chacun. */
function tmdbTitlesOf(items: MediaItem[], skip: Set<number>): TmdbTitle[] {
  const seen = new Set<number>();
  const out: TmdbTitle[] = [];
  for (const item of items) {
    const tmdbId = Number(item.ProviderIds?.Tmdb);
    if (!(tmdbId > 0) || skip.has(tmdbId) || seen.has(tmdbId)) continue;
    seen.add(tmdbId);
    out.push({ tmdbId, mediaType: item.Type === "Movie" ? "movie" : "tv" });
  }
  return out;
}

/** Les titres dont un studio est celui d'une plateforme choisie : tout de suite, sans réseau. */
function studioMatches(items: readonly MediaItem[], platformIds: readonly number[]): Set<string> {
  const names = platformIds.flatMap((pid) => PLATFORMS.find((p) => p.id === pid)?.studioNames.map((s) => s.toLowerCase()) ?? []);
  const matched = new Set<string>();
  for (const item of items) {
    const studios = item.Studios?.map((s) => s.Name?.toLowerCase()) ?? [];
    if (studios.some((s) => names.some((name) => s?.includes(name)))) matched.add(item.Id);
  }
  return matched;
}

/** Ce que le serveur Tentacle dit de ces titres sur UNE plateforme (cache serveur 24 h). */
function checkPlatform(server: { url: string; token: string }, titles: TmdbTitle[], platformId: number): Promise<CheckResult> {
  return fetch(`${server.url}/api/tmdb/check-platform`, {
    method: "POST",
    headers: { "Content-Type": "application/json", Authorization: `Bearer ${server.token}` },
    body: JSON.stringify({ tmdbIds: titles, platformId }),
  }).then((r): Promise<CheckResult> => (r.ok ? r.json() : Promise.resolve({ matchingIds: [], cacheReady: false })));
}

/** Les titres de ces plateformes, une fois, hors d'un écran (« Au hasard ») — la même règle hybride que le crochet. */
export async function filterByPlatforms(items: MediaItem[], platformIds: readonly number[], server: { url: string; token: string } | null): Promise<MediaItem[]> {
  if (platformIds.length === 0) return items;
  const studios = studioMatches(items, platformIds);
  const titles = tmdbTitlesOf(items, new Set());
  const answers = server && titles.length > 0 ? await Promise.all(platformIds.map((pid) => checkPlatform(server, titles, pid))).catch(() => []) : [];
  const matching = new Set(answers.flatMap((answer) => answer.matchingIds));
  return items.filter((item) => studios.has(item.Id) || matching.has(Number(item.ProviderIds?.Tmdb)));
}

/**
 * Filtre par plateforme de streaming — hybride, comme le web :
 * 1. Studios Jellyfin (instantané, repli si Seer n'est pas installé) ;
 * 2. TMDB via le PROXY Tentacle (`POST /api/tmdb/check-platform`, cache
 *    serveur 24 h) — aucun appel ne sort du serveur de l'utilisateur.
 *
 * Les deux exigent les studios et l'identifiant TMDB des titres : le
 * catalogue les demande dès qu'une plateforme est choisie (`catalogParams`).
 *
 * La vérification TMDB suit les PAGES : un titre chargé après la première
 * réponse est vérifié à son tour. Elle ne se faisait qu'une fois par
 * sélection — la suite du catalogue n'était plus comparée qu'aux studios.
 */
export function usePlatformFilter(items: MediaItem[], selectedPlatformIds: number[]) {
  const { storage } = useTentacleConfig();
  const selectedKey = [...selectedPlatformIds].sort((a, b) => a - b).join(",");

  // Les titres déjà vérifiés pour CETTE sélection (une réponse complète).
  const checked = useRef<{ key: string; ids: Set<number> }>({ key: "", ids: new Set() });
  const [matching, setMatching] = useState<{ key: string; ids: Set<number> }>({ key: "", ids: new Set() });
  const [retry, setRetry] = useState(0);

  // Source 1 : les studios (instantané)
  const studioMatchedIds = useMemo(() => studioMatches(items, selectedPlatformIds), [items, selectedPlatformIds]);

  // Source 2 : TMDB via le backend (un appel par plateforme, cache 24 h),
  // pour les seuls titres pas encore vérifiés.
  useEffect(() => {
    if (!selectedKey || items.length === 0) return;
    if (checked.current.key !== selectedKey) checked.current = { key: selectedKey, ids: new Set() };
    const done = checked.current.ids;
    const pending = tmdbTitlesOf(items, done);
    if (pending.length === 0) return;

    const serverUrl = storage.getItem("tentacle_server_url");
    const token = storage.getItem("tentacle_token");
    if (!serverUrl || !token) return;

    let cancelled = false;
    let retryTimer: ReturnType<typeof setTimeout> | undefined;
    const platformIds = selectedKey.split(",").map(Number);
    Promise.all(platformIds.map((pid) => checkPlatform({ url: serverUrl, token }, pending, pid)))
      .then((results) => {
        if (cancelled) return;
        setMatching((prev) => {
          const ids = new Set(prev.key === selectedKey ? prev.ids : []);
          for (const r of results) for (const id of r.matchingIds) ids.add(id);
          return { key: selectedKey, ids };
        });
        if (results.every((r) => r.cacheReady)) {
          for (const title of pending) done.add(title.tmdbId);
        } else {
          retryTimer = setTimeout(() => setRetry((n) => n + 1), RETRY_MS);
        }
      })
      .catch(() => { /* réseau indisponible : le match studios reste actif */ });
    return () => {
      cancelled = true;
      clearTimeout(retryTimer);
    };
  }, [items, selectedKey, storage, retry]);

  // Combiner : studio match OU TMDB match
  const filteredItems = useMemo(() => {
    if (selectedPlatformIds.length === 0) return items;
    const tmdbMatchingIds = matching.key === selectedKey ? matching.ids : null;
    return items.filter((item) => {
      if (studioMatchedIds.has(item.Id)) return true;
      const tmdbId = Number(item.ProviderIds?.Tmdb);
      return tmdbId > 0 && tmdbMatchingIds !== null && tmdbMatchingIds.has(tmdbId);
    });
  }, [items, selectedPlatformIds, selectedKey, studioMatchedIds, matching]);

  return { filteredItems };
}
