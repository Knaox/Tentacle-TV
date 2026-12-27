/**
 * Octave mobile — gérer une playlist et en retirer des titres : les gestes partagés du bureau
 * (`usePlaylistManageGestures`, `usePlaylistRemoval`, api-client), avec l'extension, les avis et la pile du
 * mobile. Supprimer la playlist ouverte ramène à « Playlists » ; la suppression se confirme (feuille native,
 * bouton rouge), un retrait non : son avis porte « Annuler ».
 */

import { useCallback } from "react";
import { usePathname, useRouter } from "expo-router";
import { usePlaylistManageGestures, usePlaylistRemoval, type PlaylistTarget } from "@tentacle-tv/api-client";
import type { MusicPlaylist } from "@tentacle-tv/shared/music";
import { octavePaths } from "@tentacle-tv/shared/octave/mode";
import { useOctavePagesProvider } from "../../pages/env/pagesEnv";
import { useMobileActionsUi } from "../../pages/env/useMobileActionsUi";

export function useMobilePlaylistManage() {
  const router = useRouter();
  const pathname = usePathname();
  const ui = useMobileActionsUi();
  const onDeleted = useCallback(
    (playlist: MusicPlaylist) => {
      if (pathname === octavePaths.playlist(playlist.jellyfinId)) {
        if (router.canGoBack()) router.back();
        else router.replace(octavePaths.playlists as never);
      }
    },
    [pathname, router],
  );
  const onDuplicated = useCallback((id: string) => router.push(octavePaths.playlist(id) as never), [router]);
  return usePlaylistManageGestures(useOctavePagesProvider(), ui, { onDeleted, onDuplicated });
}

/** Retirer des titres de cette playlist (le « – » du mode Modifier), avec « Annuler » dans l'avis. */
export function useMobilePlaylistRemoval(target: PlaylistTarget | null) {
  return usePlaylistRemoval(useOctavePagesProvider(), target, useMobileActionsUi());
}
