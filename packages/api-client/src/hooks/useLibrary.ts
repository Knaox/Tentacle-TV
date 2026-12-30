import { useQuery } from "@tanstack/react-query";
import type { LibraryView, MediaItem } from "@tentacle-tv/shared";
import { useJellyfinClient } from "./useJellyfinClient";
import { useUserId } from "./useUserId";

export function useLibraries(options?: { enabled?: boolean }) {
  const client = useJellyfinClient();
  const userId = useUserId();

  return useQuery({
    queryKey: ["libraries"],
    queryFn: async () => {
      const { Items: libraries } = await client.fetch<{ Items: LibraryView[] }>(
        `/Users/${userId}/Views`
      );

      // Récupérer le décompte réel + un item aléatoire par bibliothèque (en parallèle)
      const enriched = await Promise.all(
        libraries.map(async (lib) => {
          const [countRes, randomRes] = await Promise.all([
            client
              .fetch<{ TotalRecordCount: number }>(
                `/Users/${userId}/Items?ParentId=${lib.Id}` +
                  `&IncludeItemTypes=Movie,Series&Recursive=true&ExcludeLocationTypes=Virtual&IsMissing=false` +
                  `&Limit=0&EnableTotalRecordCount=true`
              )
              .catch(() => undefined),
            client
              .fetch<{ Items: Array<{ Id: string; BackdropImageTags?: string[]; ImageTags?: { Primary?: string } }> }>(
                `/Users/${userId}/Items?ParentId=${lib.Id}` +
                  `&IncludeItemTypes=Movie,Series&Recursive=true&ExcludeLocationTypes=Virtual&IsMissing=false` +
                  `&SortBy=Random&Limit=5&EnableImageTypes=Primary,Backdrop&ImageTypeLimit=1`
              )
              .catch(() => undefined),
          ]);

          const randomItems = (randomRes?.Items ?? []).map((item) => ({
            id: item.Id,
            hasBackdrop: (item.BackdropImageTags?.length ?? 0) > 0,
            hasPrimary: !!item.ImageTags?.Primary,
          }));

          return {
            ...lib,
            RecursiveItemCount: countRes?.TotalRecordCount ?? lib.ChildCount,
            _randomItems: randomItems,
          };
        })
      );

      return enriched;
    },
    enabled: !!userId && (options?.enabled ?? true),
    staleTime: 5 * 60 * 1000,
  });
}

export function useLibraryItems(
  libraryId: string | undefined,
  options?: { search?: string; limit?: number; sortBy?: string; sortOrder?: string }
) {
  const client = useJellyfinClient();
  const userId = useUserId();
  const limit = options?.limit ?? 50;
  const sortBy = options?.sortBy ?? "SortName";
  const sortOrder = options?.sortOrder ?? "Ascending";
  const search = options?.search?.trim() ?? "";

  return useQuery({
    queryKey: ["library", libraryId, "items", search, limit, sortBy, sortOrder],
    queryFn: () => {
      let url = `/Users/${userId}/Items?ParentId=${libraryId}` +
        `&SortBy=${sortBy}&SortOrder=${sortOrder}&IncludeItemTypes=Movie,Series` +
        `&Recursive=true&Fields=Overview,PrimaryImageAspectRatio,RecursiveItemCount,MediaSources,ProviderIds` +
        `&ExcludeLocationTypes=Virtual&IsMissing=false&Limit=${limit}` +
        `&EnableImageTypes=Primary,Backdrop&ImageTypeLimit=1&EnableUserData=true`;
      if (search.length >= 2) url += `&searchTerm=${encodeURIComponent(search)}`;
      return client.fetch<{ Items: MediaItem[] }>(url).then((r) =>
        r.Items.filter((item) => item.Type !== "Series" || (item.RecursiveItemCount ?? 0) > 0)
      );
    },
    enabled: !!userId && !!libraryId,
    staleTime: 2 * 60 * 1000,
  });
}

/**
 * TOUS les épisodes d'une série en une requête — le périmètre « toute la
 * série » des dialogues de mise hors ligne, sur le téléphone comme sur le
 * bureau. Mêmes champs que `useEpisodes` : tailles et pistes de chaque épisode
 * arrivent avec, sans requête par épisode.
 *
 * `enabled` est explicite : la requête ne part qu'au premier élargissement,
 * et la clé est partagée par tous les points d'entrée.
 */
export function useSeriesEpisodes(seriesId: string | undefined, options?: { enabled?: boolean }) {
  const client = useJellyfinClient();
  const userId = useUserId();

  return useQuery({
    queryKey: ["series-episodes", seriesId],
    queryFn: () =>
      client
        .fetch<{ Items: MediaItem[] }>(
          `/Shows/${seriesId}/Episodes?userId=${userId}` +
            "&Fields=Overview,PrimaryImageAspectRatio,MediaSources,MediaStreams&EnableUserData=true",
        )
        .then((response) => response.Items),
    enabled: userId !== null && seriesId !== undefined && (options?.enabled ?? true),
    staleTime: 2 * 60 * 1000,
  });
}

export function useEpisodes(seriesId: string | undefined, seasonId: string | undefined) {
  const client = useJellyfinClient();
  const userId = useUserId();

  return useQuery({
    queryKey: ["episodes", seriesId, seasonId],
    queryFn: () =>
      client
        .fetch<{ Items: MediaItem[] }>(
          `/Shows/${seriesId}/Episodes?SeasonId=${seasonId}&userId=${userId}` +
            `&Fields=Overview,PrimaryImageAspectRatio,MediaSources,MediaStreams&EnableUserData=true`
        )
        .then((r) => r.Items),
    enabled: !!userId && !!seriesId && !!seasonId,
    staleTime: 2 * 60 * 1000,
  });
}

/**
 * Les champs de la fiche complète d'un titre (`useMediaItem`) — repris tels
 * quels par qui la lit ailleurs (le lecteur TV, en direct chez Jellyfin quand
 * Tentacle ne répond plus).
 */
export const MEDIA_ITEM_FIELDS =
  "Overview,Genres,Taglines,MediaSources,MediaStreams,People,Studios,ProviderIds,Chapters,ParentId,Trickplay,RemoteTrailers,SeriesId,SeasonId,Status";

/** La fiche d'un titre — la requête de `["item", id]`, pour qui la demande hors crochet. */
export function fetchMediaItem(
  client: { fetch: <T>(path: string) => Promise<T> },
  userId: string | null,
  itemId: string,
): Promise<MediaItem> {
  return client.fetch<MediaItem>(`/Users/${userId}/Items/${itemId}?Fields=${MEDIA_ITEM_FIELDS}&EnableUserData=true`);
}

export function useMediaItem(itemId: string | undefined, options?: { enabled?: boolean }) {
  const client = useJellyfinClient();
  const userId = useUserId();

  return useQuery({
    queryKey: ["item", itemId],
    queryFn: () => fetchMediaItem(client, userId, itemId as string),
    enabled: !!userId && !!itemId && (options?.enabled ?? true),
    staleTime: 5 * 60 * 1000,
  });
}

/** Fetch all ancestors of an item — used to find which library it belongs to. */
export function useItemAncestors(itemId: string | undefined, options?: { enabled?: boolean }) {
  const client = useJellyfinClient();
  const userId = useUserId();

  return useQuery({
    queryKey: ["item-ancestors", itemId],
    queryFn: () =>
      client.fetch<Array<{ Id: string; Name: string; Type: string }>>(
        `/Items/${itemId}/Ancestors?userId=${userId}`
      ),
    enabled: !!userId && !!itemId && (options?.enabled ?? true),
    staleTime: 30 * 60 * 1000,
  });
}

export function useSimilarItems(itemId: string | undefined, parentId?: string) {
  const client = useJellyfinClient();
  const userId = useUserId();

  return useQuery({
    queryKey: ["similar", itemId],
    queryFn: () =>
      client
        .fetch<{ Items: MediaItem[] }>(
          `/Items/${itemId}/Similar?userId=${userId}&Limit=24&Fields=Overview,PrimaryImageAspectRatio,ParentId,MediaSources` +
            `&EnableImageTypes=Primary,Backdrop&ImageTypeLimit=1&EnableUserData=true`
        )
        .then((r) => r.Items),
    select: (items) => {
      if (!parentId) return items.slice(0, 12);
      const sameLib = items.filter((i) => i.ParentId === parentId);
      return (sameLib.length > 0 ? sameLib : items).slice(0, 12);
    },
    enabled: !!userId && !!itemId,
    staleTime: 5 * 60 * 1000,
  });
}

/**
 * Contenu d'une collection (BoxSet) — films/séries enfants, triés par titre.
 * Utilisé par la fiche détail (web + TV) pour rendre les collections
 * navigables (un BoxSet n'a ni MediaSources ni saisons).
 */
export function useCollectionItems(boxSetId: string | undefined) {
  const client = useJellyfinClient();
  const userId = useUserId();

  return useQuery({
    queryKey: ["collection-items", boxSetId],
    queryFn: () =>
      client
        .fetch<{ Items: MediaItem[] }>(
          `/Users/${userId}/Items?ParentId=${boxSetId}&SortBy=PremiereDate,SortName&SortOrder=Ascending` +
            `&Fields=Overview,Genres,PrimaryImageAspectRatio,MediaSources` +
            `&EnableImageTypes=Primary,Backdrop&ImageTypeLimit=1&EnableUserData=true`
        )
        .then((r) => r.Items),
    enabled: !!userId && !!boxSetId,
    staleTime: 5 * 60 * 1000,
  });
}

export function useGenres(libraryId: string | undefined) {
  const client = useJellyfinClient();
  const userId = useUserId();

  return useQuery({
    queryKey: ["genres", libraryId],
    queryFn: () =>
      client
        .fetch<{ Items: Array<{ Id: string; Name: string }> }>(
          `/Genres?ParentId=${libraryId}&UserId=${userId}&Fields=PrimaryImageAspectRatio`
        )
        .then((r) => r.Items),
    enabled: !!userId && !!libraryId,
    staleTime: 10 * 60 * 1000,
  });
}

export function useStudios(libraryId: string | undefined) {
  const client = useJellyfinClient();
  const userId = useUserId();

  return useQuery({
    queryKey: ["studios", libraryId],
    queryFn: () =>
      client
        .fetch<{ Items: Array<{ Id: string; Name: string }> }>(
          `/Studios?ParentId=${libraryId}&UserId=${userId}`
        )
        .then((r) => r.Items),
    enabled: !!userId && !!libraryId,
    staleTime: 10 * 60 * 1000,
  });
}

// Le catalogue paginé (CatalogFilters, useLibraryCatalog, prefetch) vit dans
// useLibraryCatalog.ts — extraction pour la limite de 300 lignes par fichier.

// La saga d'un film (sa rangée sur la fiche) vit dans `useSaga.ts`. Elle sort
// par ici, à côté des similaires et du contenu d'une collection : l'index du
// paquet a atteint sa limite de lignes.
export {
  useSagaView, useSagaResponse, useSagaItems, readSagaResponse, SAGA_KEY, SAGA_ITEMS_KEY,
  type SagaViewOptions, type SagaViewState,
} from "./useSaga";
