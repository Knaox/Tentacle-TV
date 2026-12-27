/**
 * Octave mobile — une rangée d'une liste qu'on peut ranger : la rangée des pages, précédée en mode « Modifier » de sa case, suivie
 * de sa poignée (la seule zone qui glisse). Au lecteur d'écran, la poignée offre « Monter » et « Descendre ».
 */
import { memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { Icon } from "@/kit";
import { SelectableTrackRow } from "../../pages/selection/SelectableTrackRow";
import { TRACK_ROW_HEIGHT, TrackRow } from "../../pages/ui/TrackRow";
import type { ReorderSlot } from "../../reorder/ReorderList";

interface ReorderRowProps {
  track: MusicTrack;
  index: number;
  list: readonly MusicTrack[];
  contextId: string;
  playing: boolean;
  onPlay: (index: number) => void;
  slot: ReorderSlot;
  editing: boolean;
  rowKey: string;
  selected: boolean;
  onToggle: (rowKey: string) => void;
  /** Hors « Modifier », là où on peut retirer : glissée vers la gauche. */
  onRemove?: (index: number) => void;
  /** Une rangée SUGGÉRÉE par « Enrichir » : marquée, et ses gestes. */
  suggested?: boolean;
  trailing?: ReactNode;
}

export const ReorderRow = memo(function ReorderRow({ track, slot, editing, rowKey, selected, onToggle, playing, onPlay, onRemove, suggested, trailing, ...row }: ReorderRowProps) {
  if (!editing) return <TrackRow {...row} track={track} playing={playing} onPlay={onPlay} onRemove={onRemove} suggested={suggested} trailing={trailing} />;
  return (
    <View style={st.row}>
      <View style={st.grow}><SelectableTrackRow {...row} track={track} rowKey={rowKey} selected={selected} onToggle={onToggle} /></View>
      {slot.handle ? <Handle title={track.title} slot={slot} /> : null}
    </View>
  );
});

export function Handle({ title, slot, height = TRACK_ROW_HEIGHT }: { title: string; slot: ReorderSlot; height?: number }) {
  const { t } = useTranslation("musicLists");
  const { t: tm } = useTranslation("music");
  return (
    <View
      {...slot.handle} accessible accessibilityRole="adjustable" accessibilityLabel={tm("listOrder.handle", { title })} accessibilityHint={t("reorderHint")}
      accessibilityActions={[{ name: "increment", label: t("moveUp") }, { name: "decrement", label: t("moveDown") }]}
      onAccessibilityAction={(event) => slot.onStep(event.nativeEvent.actionName === "increment" ? -1 : 1)}
      style={[st.handle, { height }]}
    >
      <Icon name="dots_six_vertical-regular" size={22} tone={slot.lifted ? "key" : "ink3"} />
    </View>
  );
}

const st = StyleSheet.create({
  row: { height: TRACK_ROW_HEIGHT, flexDirection: "row", alignItems: "center" },
  grow: { flex: 1, minWidth: 0 },
  handle: { width: 48, marginRight: -10, alignItems: "center", justifyContent: "center" },
});
