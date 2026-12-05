/**
 * Octave mobile — « Enrichir » sur la page d'une playlist (M-18) : l'état du serveur (`useMusicEnrich`, rien hors
 * ligne), les gestes d'une rangée suggérée — « Ajouter à la playlist » par le geste d'ajout qui existe (vers CETTE
 * playlist, là où elle fait entrer ses titres), puis la suggestion quitte la liste ; « Ne plus proposer » — et ce
 * que le bouton « garder sur l'appareil » garde : la playlist, plus ses seules suggestions `keepOffline`.
 */

import { useCallback, useMemo, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useMusicEnrich, type MusicEnrich } from "@tentacle-tv/api-client";
import type { MusicPlaylist, MusicTrack } from "@tentacle-tv/shared/music";
import { keptPlaylistTracks, type ListRow } from "@tentacle-tv/shared/octave";
import { showNotice } from "../../pages/env/notices";
import { useMobileTrackActions } from "../../pages/env/useMobileActionsUi";
import { SuggestionActions } from "./SuggestionActions";

export interface PlaylistEnrich {
  enrich: MusicEnrich;
  /** La bascule se montre (le serveur l'offre, en ligne). */
  shown: boolean;
  suggestionActions: (row: ListRow) => ReactNode;
  /** Les titres que « garder sur l'appareil » garde : la playlist et ses suggestions `keepOffline`. */
  keptTracks: readonly MusicTrack[];
}

export function usePlaylistEnrich(id: string, playlist: MusicPlaylist | undefined, tracks: readonly MusicTrack[], canAdd: boolean, offline: boolean): PlaylistEnrich {
  const { t } = useTranslation("music");
  const enrich = useMusicEnrich(offline ? null : id);
  const actions = useMobileTrackActions();
  const { dismiss, block } = enrich;
  const suggestionActions = useCallback(
    (row: ListRow) => {
      const suggestion = row.suggestion;
      if (!suggestion) return null;
      const onAdd =
        canAdd && playlist && actions.canAddToPlaylist(row.track)
          ? () => {
              void actions.addToPlaylist(row.track, playlist).then((added) => {
                if (added) void dismiss(suggestion.id);
              });
            }
          : null;
      const onBlock = () => {
        void block(suggestion.id).then((done) => showNotice(done ? "info" : "error", t(done ? "suggestions.enrich.blocked" : "suggestions.enrich.failed")));
      };
      return <SuggestionActions title={row.track.title} onAdd={onAdd} onBlock={onBlock} />;
    },
    // `dismiss` et `block` changent à chaque rendu (objet rendu par le crochet) : la playlist ouverte suffit.
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [actions, canAdd, playlist, t, enrich.state],
  );
  const keptTracks = useMemo(() => keptPlaylistTracks(tracks, enrich.enabled ? enrich.suggestions : []), [enrich.enabled, enrich.suggestions, tracks]);
  return { enrich, shown: enrich.offered && !offline, suggestionActions, keptTracks };
}
