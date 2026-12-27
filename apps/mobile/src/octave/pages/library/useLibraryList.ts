/** Octave mobile — ce que montre un rayon de la bibliothèque, rangé par le socle partagé, page après page. */
import { useCallback, useMemo } from "react";
import { useMusicAlbums, useMusicArtists, useMusicPlaylists } from "@tentacle-tv/api-client";
import type { LibraryAlbumSort, LibraryTab } from "@tentacle-tv/shared/octave";
import { useLibraryShelfView, type LibraryShelfView } from "./useLibraryShelfView";

export interface LibraryShelfList {
  view: LibraryShelfView;
  pending: boolean;
  /** Lu, et vide. */
  none: boolean;
  failed: boolean;
  loadingMore: boolean;
  more: () => void;
  reload: () => void;
}

export function useLibraryList(tab: LibraryTab, sort: LibraryAlbumSort): LibraryShelfList {
  const albums = useMusicAlbums({ sort, enabled: tab === "albums" });
  const artists = useMusicArtists({ enabled: tab === "artists" });
  const playlists = useMusicPlaylists();
  const albumList = useMemo(() => (albums.data?.pages ?? []).flatMap((page) => page.items), [albums.data]);
  const artistList = useMemo(() => (artists.data?.pages ?? []).flatMap((page) => page.items), [artists.data]);
  const view = useLibraryShelfView(tab, albumList, artistList, playlists.data);
  const paged = tab === "albums" ? albums : tab === "artists" ? artists : null;
  const { isPending, isError, refetch } = paged ?? playlists;
  const loadingMore = !!paged?.isFetchingNextPage;
  const next = paged?.fetchNextPage;
  const hasMore = !!paged?.hasNextPage;
  const more = useCallback(() => { if (hasMore && !loadingMore) void next?.(); }, [hasMore, loadingMore, next]);
  const reload = useCallback(() => void refetch(), [refetch]);
  return { view, pending: isPending, none: !isPending && !isError && view.favorites.length + view.rest.length === 0, failed: isError, loadingMore, more, reload };
}
