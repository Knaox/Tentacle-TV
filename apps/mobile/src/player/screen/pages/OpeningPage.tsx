import { memo, useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { cancelAnimation, Easing, useAnimatedStyle, useSharedValue, withRepeat, withTiming } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { PlaybackWatchItem } from "@tentacle-tv/core/generated/PlaybackWatchItem";
import { FilmTitle, RoundButton, Txt } from "@/kit";
import type { PlayerLayout } from "../screenTokens";
import { Backdrop } from "./Backdrop";

/** Une attente courte ne s'explique pas ; passé ce temps, on dit ce qui se passe. */
const EXPLAIN_AFTER_MS = 3000;

interface Props {
  layout: PlayerLayout;
  item: PlaybackWatchItem | null;
  line: string | null;
  /** Le serveur convertit ce flux : c'est lui qu'on attend. */
  prepared: boolean;
  onClose: () => void;
}

/** L'attente d'un film : son décor, son nom, une barre fine. On peut toujours repartir. */
export const OpeningPage = memo(function OpeningPage({ layout, item, line, prepared, onClose }: Props) {
  const { t } = useTranslation("player");
  const [slow, setSlow] = useState(false);
  useEffect(() => {
    const timer = setTimeout(() => setSlow(true), EXPLAIN_AFTER_MS);
    return () => clearTimeout(timer);
  }, []);
  const said = !item ? "chrome.wait.asking" : prepared ? (item.isEpisode ? "chrome.wait.preparingEpisode" : "chrome.wait.preparingFilm") : "chrome.wait.loading";
  return (
    <View style={StyleSheet.absoluteFill}>
      <Backdrop image={item?.posterUrl ?? null} />
      <View style={[st.close, { top: layout.top, left: layout.left - 12 }]}>
        <RoundButton icon="caret_down-bold" label={t("mobile.close")} kind="quiet" onPress={onClose} />
      </View>
      <View pointerEvents="none" style={st.middle}>
        {item ? <FilmTitle title={item.title} logo={item.logoUrl} max={64} lines={2} center width={Math.min(layout.width - 60, 520)} /> : null}
        {line ? <Txt kind="meta" color="rgba(255, 255, 255, 0.8)" center style={st.line}>{line}</Txt> : null}
        <Loading />
        {/* Sa place est gardée : rien ne remonte quand la phrase paraît. */}
        <Txt kind="note" color={slow ? "rgba(255, 255, 255, 0.75)" : "transparent"} center accessibilityElementsHidden={!slow}>{t(said)}</Txt>
      </View>
    </View>
  );
});

function Loading() {
  const { t } = useTranslation("player");
  const at = useSharedValue(0);
  useEffect(() => {
    at.value = withRepeat(withTiming(1, { duration: 1300, easing: Easing.bezier(0.45, 0, 0.55, 1) }), -1);
    return () => cancelAnimation(at);
  }, [at]);
  const style = useAnimatedStyle(() => ({ transform: [{ translateX: -60 + at.value * 220 }] }));
  return <View accessible accessibilityRole="progressbar" accessibilityLabel={t("loading")} style={st.track}><Animated.View style={[st.fill, style]} /></View>;
}

const st = StyleSheet.create({
  close: { position: "absolute", zIndex: 1 },
  middle: { flex: 1, alignItems: "center", justifyContent: "center", paddingHorizontal: 30 },
  line: { marginTop: 8 },
  track: { width: 160, height: 3, borderRadius: 2, overflow: "hidden", backgroundColor: "rgba(255, 255, 255, 0.2)", marginTop: 26, marginBottom: 14 },
  fill: { width: 60, height: 3, borderRadius: 2, backgroundColor: "#ffffff" },
});
