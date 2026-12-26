/** Le commutateur films / musique. Absent sans musique : ni bouton, ni place vide. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { octaveSwitchShown } from "@tentacle-tv/shared/octave/mode";
import { useEnterOctave, useLeaveOctave } from "@/octave/mode/useOctaveSwitch";
import { useOctaveModeFacts } from "@/octave/mode/useOctaveModeFacts";
import { Glass } from "../components/Glass";
import { Press } from "../components/Press";
import { Icon } from "../icons/Icon";
import { useSkin } from "../theme";
import { MORPH } from "./morph";

export type ShellMode = "films" | "music";

export function useMusicOffered(mode: ShellMode): boolean {
  const facts = useOctaveModeFacts();
  // Entre la configuration du serveur et le mot de la musique : ce que ce compte voyait la dernière fois, pas un trou.
  const waiting = !facts.fresh.settled && facts.mirrorAvailable;
  return mode === "music" || waiting || octaveSwitchShown(facts);
}

export const ModeSwitch = memo(function ModeSwitch({ mode }: { mode: ShellMode }) {
  const { styles } = useSkin();
  const { t } = useTranslation("nav");
  const enter = useEnterOctave();
  const leave = useLeaveOctave();
  const offered = useMusicOffered(mode);
  if (!offered) return null;
  const music = mode === "music";
  return (
    <View style={st.switch} accessibilityRole="tablist">
      <Glass radius={21} />
      <Animated.View layout={MORPH} style={[st.blob, { left: music ? 49 : 3 }, styles.fill.ink]} />
      <Press role="tab" label={t("modeFilms")} state={{ selected: !music }} onPress={music ? leave : undefined} hitSlop={REACH} style={st.half}>
        <Icon name={music ? "film_slate-regular" : "film_slate-fill"} size={18} tone={music ? "ink2" : "bg"} />
      </Press>
      <Press role="tab" label={t("modeMusic")} state={{ selected: music }} onPress={music ? undefined : enter} hitSlop={REACH} style={st.half}>
        <Icon name={music ? "music_notes-fill" : "music_notes-regular"} size={18} tone={music ? "bg" : "ink2"} />
      </Press>
    </View>
  );
});

/** 36 points de haut à l'œil, 46 sous le doigt. */
const REACH = { top: 5, bottom: 5 };

const st = StyleSheet.create({
  switch: { flexDirection: "row", height: 42, borderRadius: 21, padding: 3 },
  half: { width: 46, height: 36, borderRadius: 18, alignItems: "center", justifyContent: "center" },
  blob: { position: "absolute", top: 3, width: 46, height: 36, borderRadius: 18 },
});
