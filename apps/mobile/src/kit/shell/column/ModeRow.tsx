/** Dans la colonne : Vidéo ou Octave, côte à côte ; l'un sous l'autre quand elle est repliée. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { useEnterOctave, useLeaveOctave } from "@/octave/mode/useOctaveSwitch";
import { Press } from "../../components/Press";
import { Icon } from "../../icons/Icon";
import { Txt } from "../../text/Txt";
import { useSkin } from "../../theme";
import { MORPH } from "../morph";
import { useMusicOffered, type ShellMode } from "../ModeSwitch";

export const ModeRow = memo(function ModeRow({ mode, thin }: { mode: ShellMode; thin: boolean }) {
  const { styles } = useSkin();
  const { t } = useTranslation("nav");
  const enter = useEnterOctave();
  const leave = useLeaveOctave();
  if (!useMusicOffered(mode)) return null;
  const music = mode === "music";
  const half = (on: boolean, label: string, spoken: string, icon: "film_slate-fill" | "music_notes-fill", go: () => void) => (
    <Animated.View layout={MORPH} style={[st.half, thin && st.stacked]}>
      {on ? <Animated.View style={[StyleSheet.absoluteFill, st.on, styles.fill.fill2]} /> : null}
      <Press role="tab" label={spoken} state={{ selected: on }} onPress={on ? undefined : go} hitSlop={thin ? undefined : REACH} style={st.press}>
        <Icon name={icon} size={17} tone={on ? "ink" : "ink2"} />
        {thin ? null : <Txt kind="chip" tone={on ? "ink" : "ink2"} lines={1}>{label}</Txt>}
      </Press>
    </Animated.View>
  );
  return (
    <View style={[st.row, thin && st.column]} accessibilityRole="tablist">
      <Animated.View layout={MORPH} style={[StyleSheet.absoluteFill, st.ground, styles.fill.fill]} />
      {half(!music, t("video"), t("modeFilms"), "film_slate-fill", leave)}
      {half(music, "Octave", t("modeMusic"), "music_notes-fill", enter)}
    </View>
  );
});

/** 38 points de haut à l'œil, 44 sous le doigt. */
const REACH = { top: 3, bottom: 3 };

const st = StyleSheet.create({
  row: { flexDirection: "row", gap: 3, padding: 3, borderRadius: 14, marginBottom: 10 },
  column: { flexDirection: "column" },
  ground: { borderRadius: 14 },
  half: { flex: 1, height: 38, borderRadius: 11 },
  stacked: { flex: 0 },
  on: { borderRadius: 11 },
  press: { flex: 1, flexDirection: "row", alignItems: "center", justifyContent: "center", gap: 7 },
});
