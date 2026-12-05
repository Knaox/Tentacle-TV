/**
 * Octave (web) — « Enrichir » sur la page d'une playlist (M-18) : l'état du serveur (`useMusicEnrich`), les rangées
 * affichées (suggestions à leur place), le glisser qui ne compte que les entrées, et les gestes d'une suggestion —
 * « Ajouter à la playlist » par le geste d'ajout qui existe (vers CETTE playlist, là où elle fait entrer ses titres),
 * puis la suggestion quitte la liste ; « Ne plus proposer ». Le web ne garde rien hors ligne.
 */

import { useCallback, useMemo, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useMusicEnrich, type MusicEnrich, type ReorderBlock } from "@tentacle-tv/api-client";
import type { MusicPlaylist } from "@tentacle-tv/shared/music";
import { enrichListRows, entryMove, type ListRow } from "@tentacle-tv/shared/octave";
import { useOctaveActionsUi } from "../../actions/useOctaveActionsUi";
import { useTrackActions } from "../../actions/useTrackActions";
import { SuggestionButtons } from "./SuggestionButtons";

type Reorder = { block: ReorderBlock | null; onMove: (from: number, to: number) => void } | null;

export interface WebPlaylistEnrich {
  enrich: MusicEnrich;
  /** La bascule se montre (le serveur l'offre). */
  shown: boolean;
  rows: readonly ListRow[];
  reorder: Reorder;
  suggestionActions: (row: ListRow) => ReactNode;
}

export function useWebPlaylistEnrich(id: string, playlist: MusicPlaylist | undefined, rows: readonly ListRow[], reorder: Reorder, canAdd: boolean): WebPlaylistEnrich {
  const { t } = useTranslation("music");
  const enrich = useMusicEnrich(id);
  const actions = useTrackActions();
  const { notify } = useOctaveActionsUi();
  const shown = enrich.offered;
  const suggestions = useMemo(() => (shown ? enrich.suggestions : []), [enrich.suggestions, shown]);
  const shownRows = useMemo(() => enrichListRows(rows, suggestions), [rows, suggestions]);
  const shownReorder = useMemo<Reorder>(() => {
    if (!reorder || suggestions.length === 0) return reorder;
    return {
      block: reorder.block,
      onMove: (from, to) => {
        const move = entryMove(shownRows, from, to);
        if (move) reorder.onMove(move.from, move.to);
      },
    };
  }, [reorder, shownRows, suggestions.length]);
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
        void block(suggestion.id).then((done) => notify(done ? "info" : "error", t(done ? "suggestions.enrich.blocked" : "suggestions.enrich.failed")));
      };
      return <SuggestionButtons title={row.track.title} onAdd={onAdd} onBlock={onBlock} />;
    },
    // `dismiss` et `block` changent à chaque rendu (objet rendu par le crochet) : l'état d'Enrichir suffit.
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [actions, canAdd, notify, playlist, t, enrich.state],
  );
  return { enrich, shown, rows: shownRows, reorder: shownReorder, suggestionActions };
}
