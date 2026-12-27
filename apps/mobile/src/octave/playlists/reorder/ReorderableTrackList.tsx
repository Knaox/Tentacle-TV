/**
 * Octave mobile — une liste de titres (playlist, « Titres likés ») qu'on cherche, trie et RANGE par ses poignées, en mode
 * « Modifier » seulement. Le glisser et la virtualisation sont ceux de la liste de tri partagée (`ReorderList`, fil d'interface,
 * rangées de hauteur fixe). La lecture suit l'ordre AFFICHÉ.
 */
import { useCallback, useMemo, type ReactElement, type ReactNode } from "react";
import { AccessibilityInfo } from "react-native";
import { useTranslation } from "react-i18next";
import type { ReorderBlock } from "@tentacle-tv/api-client";
import type { ListRow } from "@tentacle-tv/shared/octave";
import { useSettledColor } from "@/kit";
import { PullGuard } from "@/kit/navigation/PullGuard";
import type { OctavePageScroll } from "../../layout/useOctavePageScroll";
import { usePagesCurrentKey, usePagesPlayer } from "../../pages/env/pagesPlayer";
import { markSuggested, playRow } from "../../pages/env/playFrom";
import { SELECTION_BAR_ROOM } from "../../pages/selection/useTrackSelection";
import { usePageRoom } from "../../pages/ui/MusicPage";
import { TRACK_ROW_HEIGHT } from "../../pages/ui/TrackRow";
import { ReorderList, type ReorderSlot } from "../../reorder/ReorderList";
import { ReorderRow } from "./ReorderRow";

interface Props {
  page: OctavePageScroll;
  rows: readonly ListRow[];
  contextId: string;
  header: ReactElement;
  footer?: ReactElement | null;
  /** `null` : pas de glisser ici (serveur d'avant, liste d'un autre) ; sinon pourquoi il est bloqué, ou rien. */
  reorder: { block: ReorderBlock | null; onMove: (from: number, to: number) => void } | null;
  /** Le mode « Modifier » : la seule porte des poignées et des cases. */
  editing: boolean;
  selected: ReadonlySet<string>;
  onToggle: (rowKey: string) => void;
  onRemove?: (row: ListRow) => void;
  /** Les gestes d'une rangée SUGGÉRÉE par « Enrichir ». */
  suggestionActions?: (row: ListRow) => ReactNode;
}

const rowKeyOf = (row: ListRow) => row.rowKey;
/** La barre de sélection recouvre le bas de la liste : le défilement automatique part de son bord. */
const SELECTION_BAR_COVER = 64;

export function ReorderableTrackList({ page, rows, contextId, header, footer, reorder, editing, selected, onToggle, onRemove, suggestionActions }: Props) {
  const { t } = useTranslation("musicLists");
  const player = usePagesPlayer();
  const current = usePagesCurrentKey();
  const room = usePageRoom(false);
  const lifted = useSettledColor("bg2");
  const tracks = useMemo(() => rows.map((row) => row.track), [rows]);
  // Les titres suggérés : marqués dans la file quand la liste se lit.
  const suggested = useMemo(() => new Set(rows.flatMap((row) => (row.suggestion ? [row.track.key] : []))), [rows]);
  const canDrag = editing && reorder !== null && reorder.block === null;
  const onMove = useCallback((from: number, to: number) => reorder?.onMove(from, to), [reorder]);
  // Hors ligne, seuls les titres gardés sur l'appareil partent (`playFrom`).
  const play = useCallback((index: number) => playRow(player, markSuggested(tracks, suggested), index, contextId), [contextId, player, suggested, tracks]);
  const announce = useCallback((from: number, to: number) => {
    AccessibilityInfo.announceForAccessibility(t("moved", { title: rows[from]?.track.title ?? "", position: to + 1 }));
  }, [rows, t]);
  const remove = useCallback((index: number) => { const row = rows[index]; if (row) onRemove?.(row); }, [onRemove, rows]);
  const extraData = useMemo(() => [current, selected], [current, selected]);
  const renderRow = useCallback((row: ListRow, index: number, slot: ReorderSlot) => {
    // Une suggestion n'est pas une entrée de la playlist : on ne l'en retire pas, elle a ses gestes.
    const suggestion = row.suggestion !== undefined;
    return (
      <ReorderRow
        track={row.track} index={index} list={tracks} contextId={contextId} playing={current === row.track.key} onPlay={play} slot={slot}
        editing={editing} rowKey={row.rowKey} selected={selected.has(row.rowKey)} onToggle={onToggle}
        onRemove={onRemove && !suggestion ? remove : undefined} suggested={suggestion} trailing={suggestion ? suggestionActions?.(row) : undefined}
      />
    );
  }, [contextId, current, editing, onRemove, onToggle, play, remove, selected, suggestionActions, tracks]);
  const extra = editing ? SELECTION_BAR_ROOM : 0;
  const { contentOffset, contentInsetAdjustmentBehavior } = page.scrollProps;
  const scrollProps = useMemo(
    () => ({ contentOffset, contentInsetAdjustmentBehavior, showsVerticalScrollIndicator: false, contentContainerStyle: { ...room, paddingBottom: room.paddingBottom + extra } }),
    // Les marges sont des nombres : les mêmes valeurs rendent la même liste.
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [contentOffset, contentInsetAdjustmentBehavior, room.paddingTop, room.paddingBottom, room.paddingLeft, room.paddingRight, extra],
  );
  return (
    <ReorderList
      data={rows} keyOf={rowKeyOf} rowHeight={TRACK_ROW_HEIGHT} renderRow={renderRow} onMove={canDrag ? onMove : null} extraData={extraData} onStepped={announce}
      scrollY={page.scrollY} handlers={page.handlers} listRef={page.ref} guard={PullGuard} scrollProps={scrollProps} liftedBackground={lifted}
      edgeInsets={{ top: room.paddingTop, bottom: Math.max(0, room.paddingBottom - 24) + (editing ? SELECTION_BAR_COVER : 0) }}
      header={header} footer={footer ?? null}
    />
  );
}
