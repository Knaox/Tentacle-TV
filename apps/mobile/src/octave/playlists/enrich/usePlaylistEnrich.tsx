/**
 * Octave mobile — « Enrichir » sur la page d'une playlist (M-18) : l'état vient avec la liste (`octave.listPage` › `enrich`, le même
 * sur tous les appareils du compte), et les gestes d'une rangée suggérée — « Ajouter à la playlist » par le geste d'ajout qui
 * existe, puis la suggestion quitte la liste ; « Ne plus proposer ».
 */

import { useCallback, useMemo, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useCoreGesture } from "@tentacle-tv/api-client";
import type { OctaveListEnrich } from "@tentacle-tv/core/generated/octave/OctaveListEnrich";
import type { MusicPlaylist } from "@tentacle-tv/shared/music";
import { useTrackGestures } from "../../gestures/useTrackGestures";
import { showNotice } from "../../pages/env/notices";
import { listIntent, withoutRows, type ListRow } from "../data/useListPage";
import { SuggestionActions } from "./SuggestionActions";

type EnrichAct = { op: "set"; enabled: boolean } | { op: "refresh" } | { op: "remove" | "block"; suggestionId: string };

export interface PlaylistEnrich {
  /** La bascule se montre (le serveur l'offre, en ligne) ; `null` : rien. */
  state: OctaveListEnrich | null;
  /** Un geste est en route : son bouton attend. */
  busy: boolean;
  /** Le dernier geste a échoué : l'état d'avant reste. */
  failed: boolean;
  setEnabled: (enabled: boolean) => void;
  refresh: () => void;
  suggestionActions: (row: ListRow) => ReactNode;
}

export function usePlaylistEnrich(id: string, playlist: MusicPlaylist | null, told: OctaveListEnrich | null, canAdd: boolean, offline: boolean): PlaylistEnrich {
  const { t } = useTranslation("music");
  const { canAddToPlaylist, addToPlaylist } = useTrackGestures();
  const intent = useMemo(() => listIntent(`playlist:${id}`), [id]);
  const ask = (act: EnrichAct) => ({ domain: "octave", type: "music", call: "enrich", id, ...act }) as const;
  // Allumer, éteindre, en demander d'autres : le bouton attend la réponse.
  const { run: turn, pending: busy, code } = useCoreGesture({ ask });
  // Une suggestion prise ou écartée quitte la liste sous le doigt.
  const { run: settle } = useCoreGesture({
    ask,
    show: (act: EnrichAct, cache) => { if ("suggestionId" in act) cache.patch(intent, (page) => withoutRows(page, (row) => row.suggestion?.id === act.suggestionId)); },
  });
  const suggestionActions = useCallback(
    (row: ListRow) => {
      const suggestionId = row.suggestion?.id;
      if (!suggestionId) return null;
      const onAdd = canAdd && playlist && canAddToPlaylist(row.track)
        ? () => void addToPlaylist([row.track], playlist).then((added) => { if (added) void settle({ op: "remove", suggestionId }); })
        : null;
      const onBlock = () => void settle({ op: "block", suggestionId }).then(({ ok }) => showNotice(ok ? "info" : "error", t(ok ? "suggestions.enrich.blocked" : "suggestions.enrich.failed")));
      return <SuggestionActions title={row.track.title} onAdd={onAdd} onBlock={onBlock} />;
    },
    [addToPlaylist, canAdd, canAddToPlaylist, playlist, settle, t],
  );
  return {
    state: told?.offered && !offline ? told : null,
    busy,
    failed: code !== null,
    setEnabled: (enabled) => void turn({ op: "set", enabled }),
    refresh: () => void turn({ op: "refresh" }),
    suggestionActions,
  };
}
