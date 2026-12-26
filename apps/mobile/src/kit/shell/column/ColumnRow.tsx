/** Une ligne de la colonne : l'icône, son nom. Repliée, il ne reste que l'icône, au centre. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeIn, FadeOut } from "react-native-reanimated";
import { haptic } from "@/utils/haptics";
import { CountBadge, Dot } from "../../components/Badge";
import { Press } from "../../components/Press";
import { ActionGradient } from "../../components/SkinGradient";
import { TIME } from "../../motion";
import { Txt } from "../../text/Txt";
import { MORPH } from "../morph";
import type { ShellTab } from "../shellTypes";

export interface ColumnRowProps {
  label: string;
  spokenLabel?: string;
  icon: ShellTab["icon"];
  on?: boolean;
  thin: boolean;
  count?: number;
  busy?: boolean;
  onPress: () => void;
  onLongPress?: () => void;
}

export const ColumnRow = memo(function ColumnRow({ label, spokenLabel, icon, on = false, thin, count, busy, onPress, onLongPress }: ColumnRowProps) {
  return (
    <Animated.View layout={MORPH} style={[st.row, thin && st.thin]}>
      {on ? <View style={[StyleSheet.absoluteFill, st.ground]}><ActionGradient style={st.gradient} /></View> : null}
      <Press
        role="tab"
        scale={0.97}
        label={spokenLabel ?? label}
        state={{ selected: on }}
        onPress={() => { haptic("select"); onPress(); }}
        onLongPress={onLongPress}
        style={[st.press, thin && st.center]}
      >
        <View>
          {icon(on, thin ? 21 : 19, "ink")}
          {thin && count ? <CountBadge count={count} style={st.corner} /> : null}
          {busy ? <Dot style={st.dot} /> : null}
        </View>
        {thin ? null : (
          <Animated.View entering={FadeIn.duration(TIME.tab).delay(90)} exiting={FadeOut.duration(90)} style={st.words}>
            <Txt kind={on ? "metaStrong" : "meta"} tone={on ? "ink" : "ink2"} lines={1} style={st.name}>{label}</Txt>
            {count ? <CountBadge count={count} /> : null}
          </Animated.View>
        )}
      </Press>
    </Animated.View>
  );
});

const st = StyleSheet.create({
  row: { height: 44, borderRadius: 12 },
  thin: { height: 46 },
  ground: { borderRadius: 12, overflow: "hidden" },
  gradient: { opacity: 0.62 },
  press: { flex: 1, flexDirection: "row", alignItems: "center", gap: 12, paddingHorizontal: 12 },
  center: { justifyContent: "center", paddingHorizontal: 0 },
  words: { flex: 1, flexDirection: "row", alignItems: "center", gap: 8 },
  name: { flex: 1 },
  corner: { position: "absolute", top: -8, right: -12 },
  dot: { position: "absolute", top: -2, right: -4 },
});
