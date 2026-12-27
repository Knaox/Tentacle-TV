/** Un onglet : son icône, son mot. Repliée, le mot s'efface et l'icône descend au centre de son rond. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { Press } from "../../components/Press";
import { CountBadge, Dot } from "../../components/Badge";
import { Txt } from "../../text/Txt";
import { useSkin } from "../../theme";
import { glassInks } from "../../components/glassTint";
import { haptic } from "@/utils/haptics";
import { BAR } from "../barGeometry";
import type { ShellTab } from "../shellTypes";

const ICON = 22;
const GAP = 3;
const LABEL = 14;
const ROOM = BAR.height - 2 * BAR.inset;
const ICON_TOP = (ROOM - ICON - GAP - LABEL) / 2;
const ICON_DROP = (ROOM - ICON) / 2 - ICON_TOP;

interface BarTabProps {
  tab: ShellTab;
  on: boolean;
  /** Celui qui reste quand la barre se replie. */
  shown: boolean;
  /** La barre se replie et ce n'est pas l'onglet où l'on est : il s'efface. */
  hidden: boolean;
  fold: SharedValue<number>;
  onLabel: (key: string, width: number) => void;
}

export const BarTab = memo(function BarTab({ tab, on, shown, hidden, fold, onLabel }: BarTabProps) {
  const { mode } = useSkin();
  const tone = on ? glassInks(mode).lit : glassInks(mode).word;
  const whole = useAnimatedStyle(() => ({ opacity: shown ? 1 : 1 - Math.min(1, fold.value * 2) }), [shown]);
  const iconStyle = useAnimatedStyle(() => ({ transform: [{ translateY: fold.value * ICON_DROP }] }));
  const labelStyle = useAnimatedStyle(() => ({ opacity: 1 - Math.min(1, fold.value * 2.2) }));
  return (
    <Animated.View style={[st.fill, whole]} accessibilityElementsHidden={hidden} importantForAccessibility={hidden ? "no-hide-descendants" : "auto"}>
      <Press
        role="tab"
        scale={0.92}
        label={tab.spokenLabel ?? tab.label}
        state={{ selected: on }}
        onPress={() => { haptic("select"); tab.onPress(); }}
        onLongPress={tab.onLongPress}
        style={st.fill}
      >
        <Animated.View style={[st.icon, iconStyle]}>
          {tab.icon(on, ICON, glassInks(mode).lit)}
          {tab.count ? <CountBadge count={tab.count} style={st.count} /> : null}
          {tab.busy ? <Dot style={st.dot} /> : null}
        </Animated.View>
        <Animated.View style={[st.label, labelStyle]} pointerEvents="none">
          {/* Le mot se mesure à sa largeur naturelle ; l'onglet lui donne sa place. */}
          <View onLayout={(e) => onLabel(tab.key, Math.ceil(e.nativeEvent.layout.width))}>
            <Txt kind="tag" tone={tone} lines={1} allowFontScaling={false} style={st.word}>{tab.label}</Txt>
          </View>
        </Animated.View>
      </Press>
    </Animated.View>
  );
});

const st = StyleSheet.create({
  fill: { flex: 1 },
  icon: { position: "absolute", left: 0, right: 0, top: ICON_TOP, height: ICON, alignItems: "center" },
  label: { position: "absolute", left: -20, right: -20, top: ICON_TOP + ICON + GAP, alignItems: "center" },
  word: { fontSize: 11.5, lineHeight: LABEL },
  count: { position: "absolute", top: -6, left: "50%", marginLeft: 6 },
  dot: { position: "absolute", top: -2, left: "50%", marginLeft: 10 },
});
