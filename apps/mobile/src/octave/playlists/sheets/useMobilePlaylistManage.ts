/**
 * Octave mobile — gérer une playlist et en retirer des titres : les gestes partagés du bureau
 * (`usePlaylistManageGestures`, `usePlaylistRemoval`, api-client), avec l'extension, les avis et la pile du
 * mobile. Supprimer la playlist ouverte ramène à « Playlists » ; la suppression se confirme (feuille native,
 * bouton rouge), un retrait non : son avis porte « Annuler ».
 */

import { useCallback } from "react";
import { usePathname, useRouter } from "expo-router";
import { askCore, usePlaylistManageGestures, usePlaylistRemoval, whenCoreDoorSettled, type PlaylistRemovalEngine, type PlaylistTarget } from "@tentacle-tv/api-client";
import type { MusicPlaylist } from "@tentacle-tv/shared/music";
import type { RemovalPlan } from "@tentacle-tv/shared/octave";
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

/** Cent titres partent un par un : on attend plus qu'une réponse ordinaire. */
const LONG = 180_000;

/** Le moteur retire et remet (la même séquence qu'au bureau) ; l'écran ne fait que le dire. */
const REMOVAL: PlaylistRemovalEngine = {
  async remove(playlistId, keys) {
    const door = await whenCoreDoorSettled();
    const told = door ? await askCore(door, { domain: "octave", type: "playlistRemove", playlistId, keys, byTrack: false }, LONG) : null;
    return told?.ok ? (told.data as RemovalPlan) : { entries: [], waits: [] };
  },
  async restore(playlistId, removed) {
    const door = await whenCoreDoorSettled();
    const told = door ? await askCore(door, { domain: "octave", type: "playlistRestore", playlistId, removed }, LONG) : null;
    return !!told?.ok && told.data;
  },
};

/** Retirer des titres de cette playlist (le « – » du mode Modifier), avec « Annuler » dans l'avis. */
export function useMobilePlaylistRemoval(target: PlaylistTarget | null) {
  return usePlaylistRemoval(useOctavePagesProvider(), target, useMobileActionsUi(), REMOVAL);
}
