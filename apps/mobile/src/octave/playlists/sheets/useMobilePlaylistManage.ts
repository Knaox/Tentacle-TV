/**
 * Octave mobile — gérer une playlist et en retirer des titres : le moteur le fait (`octave.playlistDelete`, `playlistCopy`,
 * `playlistRemove`…), l'écran le dit et va où il faut. Supprimer la playlist ouverte ramène à « Playlists » ; la suppression se
 * confirme (feuille native, bouton rouge), un retrait non : son avis porte « Annuler ».
 */

import { useCallback, useMemo } from "react";
import { usePathname, useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import type { MusicPlaylist } from "@tentacle-tv/shared/music";
import { octavePaths } from "@tentacle-tv/shared/octave/mode";
import { octaveAsk } from "../../gestures/octaveAsk";
import { showRefusal } from "../../gestures/useTrackGestures";
import { showNotice } from "../../pages/env/notices";
import type { ListRow } from "../data/useListPage";

/** Le nom d'une copie se coupe là où le serveur le coupe. */
const NAME_MAX = 200;

export interface PlaylistManage {
  rename: (playlist: MusicPlaylist, name: string) => Promise<boolean>;
  /** La crée, vide, et rend son identifiant ; `null` : refusée. */
  create: (name: string) => Promise<string | null>;
  deletePlaylist: (playlist: MusicPlaylist) => Promise<void>;
  duplicate: (playlist: MusicPlaylist) => Promise<void>;
}

export function useMobilePlaylistManage(): PlaylistManage {
  const { t } = useTranslation("music");
  const router = useRouter();
  const pathname = usePathname();
  return useMemo(() => ({
    async rename(playlist, name) {
      const detail = await octaveAsk({ type: "music", call: "updatePlaylist", id: playlist.jellyfinId, name });
      if (!detail) showRefusal(null, t);
      else showNotice("success", t("playlistManage.saved", { name: (detail as MusicPlaylist).name }));
      return detail !== null;
    },
    async create(name) {
      const told = await octaveAsk({ type: "playlistCreate", name, tracks: [] });
      if (!told) showRefusal(null, t);
      return told?.playlistId ?? null;
    },
    async deletePlaylist(playlist) {
      if ((await octaveAsk({ type: "playlistDelete", playlistId: playlist.jellyfinId })) === null) return showRefusal(null, t);
      if (pathname === octavePaths.playlist(playlist.jellyfinId)) {
        if (router.canGoBack()) router.back();
        else router.replace(octavePaths.playlists as never);
      }
      showNotice("success", t("playlistManage.deleted", { name: playlist.name }));
    },
    async duplicate(playlist) {
      const name = t("playlistManage.copyName", { name: playlist.name }).slice(0, NAME_MAX);
      const told = await octaveAsk({ type: "playlistCopy", playlistId: playlist.jellyfinId, name });
      if (!told) return showRefusal(null, t);
      const open = () => router.push(octavePaths.playlist(told.playlistId) as never);
      showNotice("success", t(told.partial ? "playlistManage.duplicatedPartial" : "playlistManage.duplicated", { name }), { action: { label: t("playlistManage.open"), onPress: open } });
    },
  }), [pathname, router, t]);
}

/**
 * Retirer des titres de cette playlist (le « – » du mode Modifier), avec « Annuler » dans l'avis. Ils quittent la page avant que le
 * serveur ait répondu ; ce qu'il refuse y revient.
 */
export function usePlaylistRemoval(playlistId: string, name: string | null): (rows: readonly ListRow[], keys: ReadonlySet<string>) => void {
  const { t } = useTranslation("music");
  return useCallback((rows, keys) => {
    const chosen = rows.filter((row) => keys.has(row.rowKey) && !row.suggestion);
    if (name === null || chosen.length === 0) return;
    void octaveAsk({ type: "playlistRemove", playlistId, keys: chosen.map((row) => row.rowKey), byTrack: false }).then((gone) => {
      const count = gone ? gone.entries.length + gone.waits.length : 0;
      if (!gone || count === 0) return showRefusal(null, t);
      const only = count === 1 ? ((gone.entries[0] ?? gone.waits[0])!.track as { title: string }).title : null;
      const undo = () => void octaveAsk({ type: "playlistRestore", playlistId, removed: gone }).then((back) => (back ? showNotice("success", t("playlist.restored", { name })) : showRefusal(null, t)));
      showNotice("success", only !== null ? t("playlist.removedOne", { title: only, name }) : t("playlist.removedMany", { count, name }), { action: { label: t("playlist.undo"), onPress: undo } });
    });
  }, [name, playlistId, t]);
}
