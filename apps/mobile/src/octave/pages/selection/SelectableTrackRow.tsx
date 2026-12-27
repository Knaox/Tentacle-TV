/** Octave mobile — une rangée de titre EN SÉLECTION : la case à gauche, la rangée inerte, et toute la largeur coche ou décoche. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { Press } from "@/kit";
import { haptic } from "@/utils/haptics";
import { TrackRow, type TrackRowProps } from "../ui/TrackRow";
import { SelectionCheck } from "./SelectionCheck";

interface Props extends Pick<TrackRowProps, "index" | "list" | "contextId" | "numbered" | "byline" | "hide"> {
  track: MusicTrack;
  selected: boolean;
  /** La clé de la rangée dans la sélection (`rowKey` d'une liste, la clé du titre ailleurs). */
  rowKey: string;
  onToggle: (key: string) => void;
}

const noop = () => undefined;

export const SelectableTrackRow = memo(function SelectableTrackRow({ track, selected, onToggle, rowKey, ...row }: Props) {
  const { t } = useTranslation("music");
  return (
    <Press role="checkbox" state={{ checked: selected }} label={t("selection.select", { title: track.title })} scale={0.985} onPress={() => { haptic("select"); onToggle(rowKey); }} style={st.row}>
      <SelectionCheck selected={selected} />
      <View style={st.words} pointerEvents="none"><TrackRow {...row} track={track} playing={false} onPlay={noop} editing /></View>
    </Press>
  );
});

const st = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center", gap: 14 },
  words: { flex: 1, minWidth: 0 },
});
