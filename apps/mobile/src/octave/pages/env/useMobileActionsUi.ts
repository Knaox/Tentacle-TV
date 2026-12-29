/**
 * Octave mobile — l'interface des gestes sur un titre (`OctaveActionsUi`
 * d'api-client) : les mots de l'espace `music`, les avis des pages, le stockage
 * préchargé de l'appareil. Les gestes eux-mêmes sont ceux du bureau.
 */

import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { askCore, likeOverrideOf, useBulkTrackGestures, useTrackActions, type BulkTrackGestures, type OctaveActionsUi, type TrackActions, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import { showNotice } from "./notices";
import { useDeviceStore, useOctavePagesProvider } from "./pagesEnv";
import { usePagesPlayer } from "./pagesPlayer";

/** Un titre qui quitte une playlist gardée quitte aussi l'appareil, une fois l'avis « Annuler » passé, sauf s'il est gardé ailleurs : au moteur. */
const removedFromPlaylist: OctaveActionsUi["onRemovedFromPlaylist"] = (playlistId, tracks, stillListed) => {
  const removed = tracks.map((track) => track.key).filter((key) => !stillListed.has(key));
  void whenCoreDoorSettled().then((door) => door && askCore(door, { domain: "octave", type: "offlineSyncSignal", playlistId, removed }));
};

export function useMobileActionsUi(): OctaveActionsUi {
  const { t } = useTranslation("music");
  const store = useDeviceStore();
  return useMemo(() => ({ t: t as OctaveActionsUi["t"], notify: showNotice, store, onRemovedFromPlaylist: removedFromPlaylist }), [t, store]);
}

/** Les gestes sur un titre (cœur, playlists), branchés sur l'extension et le lecteur du mobile. */
export function useMobileTrackActions(): TrackActions {
  const actions = useTrackActions(useOctavePagesProvider(), null, useMobileActionsUi());
  const player = usePagesPlayer();
  // La file du moteur porte aussi le cœur de ses titres.
  return useMemo(() => ({
    ...actions,
    toggleLike: (track, options) => {
      player?.markFavorite(track.key, !(likeOverrideOf(track.key) ?? track.favorite));
      actions.toggleLike(track, options);
    },
  }), [actions, player]);
}

/** Les gestes GROUPÉS vers une playlist (sélection, tout un album) : ceux du bureau, règle de doublon groupée comprise. */
export function useMobileBulkGestures(): BulkTrackGestures {
  const actions = useMobileTrackActions();
  return useBulkTrackGestures(useOctavePagesProvider(), useMobileActionsUi(), actions.canAddToPlaylist);
}
