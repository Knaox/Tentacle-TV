import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { SoftGradient } from "../background/SoftGradient";
import { useStageSound } from "../cards/trailerPreviewPort";
import { Icon } from "../icons/Icon";
import { FOCUS_WHITE } from "../skin/skin";
import { text } from "../theme/tokens";

/** Le voile sous le titre, pendant la vidéo : sa hauteur et son noir (`.trl span`). */
const WATCH = { height: 158, colors: ["rgba(10, 10, 12, 0)", "rgba(10, 10, 12, 0.88)"], side: 28, bottom: 24 };

/** Le titre et le haut-parleur, sur la bande-annonce (`.trl span`) ; le haut-parleur dit si le son est coupé. */
export const TrailerCaption = memo(function TrailerCaption({ title, width, radius }: { title: string; width: number; radius: number }) {
  const sound = useStageSound();
  return (
    <>
      <View style={[styles.veil, { width, borderBottomLeftRadius: radius, borderBottomRightRadius: radius }]}>
        <SoftGradient width={width} height={WATCH.height} colors={WATCH.colors} />
      </View>
      <View style={[styles.caption, { width: width - 2 * WATCH.side }]}>
        <Text style={[text.d3, styles.title]} numberOfLines={1}>{title}</Text>
        <Icon name={sound === "paused" ? "pause" : sound === "muted" ? "muted" : "audio"} size={34} color={FOCUS_WHITE} filled />
      </View>
    </>
  );
});

const styles = StyleSheet.create({
  veil: { position: "absolute", left: 0, bottom: 0, height: WATCH.height, overflow: "hidden", borderCurve: "circular" },
  caption: { position: "absolute", left: WATCH.side, bottom: WATCH.bottom, flexDirection: "row", alignItems: "flex-end", justifyContent: "space-between", gap: 20 },
  title: { color: FOCUS_WHITE, flexShrink: 1 },
});
