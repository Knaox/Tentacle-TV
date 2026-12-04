/**
 * Octave — les playlists du compte (des playlists JELLYFIN, contrat). Chaque
 * geste sur une playlist ouverte se voit tout de suite (optimiste : insérer à
 * une position, déplacer, retirer), puis la réponse du serveur — la playlist
 * telle que Jellyfin la tient — remplace l'optimiste ; un refus le défait.
 */

import { useCallback } from "react";
import { useMutation, useQuery, useQueryClient, type QueryClient } from "@tanstack/react-query";
import type { MusicPlaylistDetail, MusicTrack } from "@tentacle-tv/shared/music";
import { musicApi } from "./musicApi";
import { insertedEntries, movedEntries, removedEntry } from "./musicCachePatch";
import { musicKeys } from "./musicQueryKeys";
import { useMusicCapability } from "./useMusicLibrary";

export function useMusicPlaylists(options: { enabled?: boolean } = {}) {
  const capable = useMusicCapability();
  return useQuery({
    queryKey: musicKeys.playlists(),
    queryFn: ({ signal }) => musicApi.playlists(signal),
    enabled: capable && options.enabled !== false,
    staleTime: 60_000,
  });
}

export function useMusicPlaylist(id: string | null | undefined) {
  const capable = useMusicCapability();
  return useQuery({
    queryKey: musicKeys.playlist(id ?? ""),
    queryFn: ({ signal }) => musicApi.playlist(id!, signal),
    enabled: capable && !!id,
    staleTime: 30_000,
  });
}

/**
 * Lire une playlist À LA DEMANDE (avant un ajout : le titre y est-il déjà ? ; avant un retrait depuis le lecteur) :
 * le cache s'il est frais, sinon une requête — sans monter une requête par playlist dans chaque menu.
 */
export function useMusicPlaylistReader(): (id: string) => Promise<MusicPlaylistDetail> {
  const qc = useQueryClient();
  return useCallback(
    (id: string) => qc.fetchQuery({ queryKey: musicKeys.playlist(id), queryFn: ({ signal }) => musicApi.playlist(id, signal), staleTime: 30_000 }),
    [qc],
  );
}

type Edit = (entries: MusicPlaylistDetail["entries"]) => MusicPlaylistDetail["entries"];

/** Un geste optimiste sur une playlist ouverte : retouche, réponse du serveur, ou retour arrière. */
function usePlaylistEdit<V extends { playlistId: string }>(run: (vars: V) => Promise<MusicPlaylistDetail>, edit: (vars: V) => Edit | null) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: run,
    onMutate: async (vars: V) => {
      const key = musicKeys.playlist(vars.playlistId);
      await qc.cancelQueries({ queryKey: key });
      const previous = qc.getQueryData<MusicPlaylistDetail>(key);
      const change = edit(vars);
      if (previous && change) {
        const entries = change(previous.entries);
        qc.setQueryData<MusicPlaylistDetail>(key, { ...previous, entries, trackCount: entries.length });
      }
      return { previous };
    },
    onError: (_error, vars, context) => {
      if (context?.previous) qc.setQueryData(musicKeys.playlist(vars.playlistId), context.previous);
    },
    onSuccess: (detail, vars) => {
      qc.setQueryData(musicKeys.playlist(vars.playlistId), detail);
    },
    onSettled: () => {
      void qc.invalidateQueries({ queryKey: musicKeys.playlists() });
    },
  });
}

/** Ajouter des titres, à une position (fin si absente). `tracks` permet l'optimiste ; sans eux, la réponse fait foi. */
export function useAddToMusicPlaylist() {
  return usePlaylistEdit(
    (v: { playlistId: string; itemIds: string[]; position?: number; place?: "top" | "end"; tracks?: MusicTrack[] }) =>
      musicApi.insertEntries(v.playlistId, v.itemIds, v.position, v.place),
    (v) => (v.tracks?.length ? (entries) => insertedEntries(entries, v.tracks!, v.position) : null),
  );
}

export function useMoveMusicPlaylistEntry() {
  return usePlaylistEdit(
    (v: { playlistId: string; entryId: string; position: number }) => musicApi.moveEntry(v.playlistId, v.entryId, v.position),
    (v) => (entries) => movedEntries(entries, v.entryId, v.position),
  );
}

export function useRemoveMusicPlaylistEntry() {
  return usePlaylistEdit(
    (v: { playlistId: string; entryId: string }) => musicApi.removeEntry(v.playlistId, v.entryId),
    (v) => (entries) => removedEntry(entries, v.entryId),
  );
}

export function useRenameMusicPlaylist() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (v: { playlistId: string; name: string }) => musicApi.renamePlaylist(v.playlistId, v.name),
    onSuccess: (detail, v) => {
      qc.setQueryData(musicKeys.playlist(v.playlistId), detail);
      void qc.invalidateQueries({ queryKey: musicKeys.playlists() });
    },
  });
}

/** Le nom et/ou la description d'une playlist : la réponse (la playlist telle que Jellyfin la tient) fait foi. */
export function useUpdateMusicPlaylistDetails() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (v: { playlistId: string; name?: string; description?: string }) =>
      musicApi.updatePlaylistDetails(v.playlistId, { ...(v.name !== undefined && { name: v.name }), ...(v.description !== undefined && { description: v.description }) }),
    onSuccess: (detail, v) => {
      qc.setQueryData(musicKeys.playlist(v.playlistId), detail);
      void qc.invalidateQueries({ queryKey: musicKeys.playlists() });
      void qc.invalidateQueries({ queryKey: musicKeys.home() });
    },
  });
}

/** Où entrent les nouveaux titres d'une playlist (`music.newTracksPlace`) : la réponse fait foi. */
export function useSetMusicPlaylistNewTracks() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (v: { playlistId: string; place: "top" | "bottom" }) => musicApi.setPlaylistNewTracks(v.playlistId, v.place),
    onSuccess: (detail, v) => {
      qc.setQueryData(musicKeys.playlist(v.playlistId), detail);
      void qc.invalidateQueries({ queryKey: musicKeys.playlists() });
    },
  });
}

/** Un lot d'identifiants par requête : la création et l'ajout en acceptent 500 au plus. */
const DUPLICATE_BATCH = 500;

/**
 * Dupliquer une playlist : une playlist NEUVE du compte, avec les titres de la bibliothèque dans le même ordre
 * (création puis ajouts à la fin, par lots). Les entrées en attente d'une extension ne se copient pas.
 */
export async function duplicateInBatches(
  api: Pick<typeof musicApi, "createPlaylist" | "insertEntries">,
  name: string,
  itemIds: readonly string[],
): Promise<MusicPlaylistDetail> {
  const ids = [...new Set(itemIds)];
  let detail = await api.createPlaylist(name, ids.slice(0, DUPLICATE_BATCH));
  for (let at = DUPLICATE_BATCH; at < ids.length; at += DUPLICATE_BATCH) {
    detail = await api.insertEntries(detail.jellyfinId, ids.slice(at, at + DUPLICATE_BATCH));
  }
  return detail;
}

export function useDuplicateMusicPlaylist() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (v: { name: string; itemIds: readonly string[] }) => duplicateInBatches(musicApi, v.name, v.itemIds),
    onSuccess: (detail) => {
      qc.setQueryData(musicKeys.playlist(detail.jellyfinId), detail);
      void qc.invalidateQueries({ queryKey: musicKeys.playlists() });
    },
  });
}

export function useCreateMusicPlaylist() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (v: { name: string; itemIds?: string[] }) => musicApi.createPlaylist(v.name, v.itemIds ?? []),
    onSuccess: (detail) => {
      qc.setQueryData(musicKeys.playlist(detail.jellyfinId), detail);
      void qc.invalidateQueries({ queryKey: musicKeys.playlists() });
    },
  });
}

export function useDeleteMusicPlaylist() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (v: { playlistId: string }) => musicApi.deletePlaylist(v.playlistId),
    onSuccess: (_ok, v) => forgetPlaylist(qc, v.playlistId),
  });
}

function forgetPlaylist(qc: QueryClient, playlistId: string): void {
  qc.removeQueries({ queryKey: musicKeys.playlist(playlistId) });
  void qc.invalidateQueries({ queryKey: musicKeys.playlists() });
  void qc.invalidateQueries({ queryKey: musicKeys.home() });
}
