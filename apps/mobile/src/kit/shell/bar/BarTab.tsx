/** Un onglet : son icône, son mot. Repliée, le mot s'efface et l'icône descend au centre de son rond. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { Press } from "../../components/Press";
import { CountBadge, Dot } from "../../components/Badge";
import { Txt } from "../../text/Txt";
import { useSkin } from "../../theme";
import { glassInks } from "../../components/glassInks";
import { haptic } from "@/utils/haptics";
import { BAR, WORD } from "../barGeometry";
import type { ShellTab } from "../shellTypes";

const ICON = 22;
const GAP = 2;
const LABEL = 16;
const ROOM = BAR.height - 2 * BAR.inset;
const ICON_TOP = (ROOM - ICON - GAP - LABEL) / 2;
const ICON_DROP = (ROOM - ICON) / 2 - ICON_TOP;

/** Replié, le visage a le rond pour lui seul : de 28 à 36 points. */
const FACE_GROWS = 0.28;

interface BarTabProps {
  tab: ShellTab;
  on: boolean;
  /** Celui qui reste quand la barre se replie. */
  shown: boolean;
  /** La barre se replie et ce n'est pas l'onglet où l'on est : il s'efface. */
  hidden: boolean;
  fold: SharedValue<number>;
  /** Le corps des mots, le même pour toute la barre, et la largeur donnée à celui-ci (`fitTabs`). */
  size: number;
  word: number;
  onLabel: (key: string, width: number) => void;
}

export const BarTab = memo(function BarTab({ tab, on, shown, hidden, fold, size, word, onLabel }: BarTabProps) {
  const { mode } = useSkin();
  const tone = on ? glassInks(mode).lit : glassInks(mode).word;
  const whole = useAnimatedStyle(() => ({ opacity: shown ? 1 : 1 - Math.min(1, fold.value * 2) }), [shown]);
  const grows = tab.face ? FACE_GROWS : 0;
  const iconStyle = useAnimatedStyle(() => ({ transform: [{ translateY: fold.value * ICON_DROP }, { scale: 1 + fold.value * grows }] }), [grows]);
  const labelStyle = useAnimatedStyle(() => ({ opacity: 1 - Math.min(1, fold.value * 2.2) }));
  return (
    <Animated.View style={[st.fill, whole]} accessibilityElementsHidden={hidden} importantForAccessibility={hidden ? "no-hide-descendants" : "auto"}>
      <Press
        role="tab"
        scale={0.92}
        label={[tab.spokenLabel ?? tab.label, tab.count || null].filter(Boolean).join(", ")}
        state={{ selected: on }}
        onPress={() => { haptic("select"); tab.onPress(); }}
        onLongPress={tab.onLongPress}
        style={st.fill}
      >
        <Animated.View style={[st.icon, iconStyle]}>
          {tab.icon(on, ICON)}
          {tab.count ? <CountBadge count={tab.count} style={[st.count, tab.count > 9 && st.wideCount]} /> : null}
          {tab.busy ? <Dot style={st.dot} /> : null}
        </Animated.View>
        <Animated.View style={[st.label, labelStyle]} pointerEvents="none">
          {/* Sa largeur à lui, pas celle de l'onglet : repliée, la barre l'efface sans le couper en route. */}
          <Txt kind="tag" tone={tone} lines={1} center allowFontScaling={false} style={[st.word, { fontSize: size, width: Math.ceil(word) + 1 }]}>{tab.label}</Txt>
        </Animated.View>
      </Press>
      {/* Le même mot, au corps de base et sans borne : c'est lui qu'on mesure. */}
      <View pointerEvents="none" style={st.ruler} accessibilityElementsHidden importantForAccessibility="no-hide-descendants">
        <View onLayout={(e) => onLabel(tab.key, Math.ceil(e.nativeEvent.layout.width))}>
          <Txt kind="tag" lines={1} allowFontScaling={false} style={st.word}>{tab.label}</Txt>
        </View>
      </View>
    </Animated.View>
  );
});

const st = StyleSheet.create({
  fill: { flex: 1 },
  icon: { position: "absolute", left: 0, right: 0, top: ICON_TOP, height: ICON, alignItems: "center", justifyContent: "center" },
  label: { position: "absolute", left: -20, right: -20, top: ICON_TOP + ICON + GAP, alignItems: "center" },
  word: { fontSize: WORD.base, lineHeight: LABEL },
  ruler: { position: "absolute", left: 0, top: 0, width: 600, opacity: 0, alignItems: "flex-start" },
  count: { position: "absolute", top: -6, left: "50%", marginLeft: 6 },
  // Deux chiffres : elle se rapproche de l'icône, et reste dans son onglet.
  wideCount: { marginLeft: 1 },
  dot: { position: "absolute", top: -2, left: "50%", marginLeft: 10 },
});
