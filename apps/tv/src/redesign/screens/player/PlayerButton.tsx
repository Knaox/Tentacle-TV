import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { FocusTarget } from "../../focus/FocusTarget";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { Icon, type IconName } from "../../icons/Icon";
import { pressScale, usePressProgress } from "../../motion/pressProgress";
import { focusScale } from "../../render/focusScale";
import { FOCUS_INK, FOCUS_WHITE } from "../../skin/skin";
import { fonts } from "../../theme/tokens";
import { CountdownLine } from "./CountdownLine";
import { CONTROLS_HEIGHT, CORNER_BUTTON } from "./playerLayout";
import type { Countdown } from "./playerTypes";
import { FLOATING, PLAYER } from "./surfaces";

/**
 * Le bouton du lecteur : BLANC au focus, encre noire, d'un coup ; au repos,
 * l'un des deux habits que l'image demande.
 *
 * - la rangée de commandes : NU, posé sur le voile du bas — un rond quand son
 *   dessin suffit (`text` absent), un libellé écrit sinon ;
 * - le coin (`floating`) : à même l'image, sur du graphite ; `countdown`
 *   remplit la ligne de son bas quand le geste part tout seul.
 *
 * `inert` : le même dessin sans sa cible — la copie qu'on laisse voir sous un
 * volet, ou pendant l'avance (`OsdStill`).
 */

export interface PlayerButtonProps {
  /** Ce que dit un lecteur d'écran. */
  label: string;
  /** Le libellé écrit ; absent : un rond. */
  text?: string;
  icon?: IconName;
  /** Un bouton posé à même l'image (le coin). */
  floating?: boolean;
  countdown?: Countdown | null;
  focusKey?: string;
  onPress?: () => void;
  inert?: boolean;
}

export const PlayerButton = memo(function PlayerButton(props: PlayerButtonProps) {
  if (props.inert) return <Face {...props} focused={false} />;
  return (
    <FocusTarget focusKey={props.focusKey} onPress={props.onPress} accessibilityLabel={props.label}>
      {(focused) => <Body {...props} focused={focused} />}
    </FocusTarget>
  );
});

const LIFT = focusScale(TV_STAGE.focus.buttonScale) - 1;

function Body(props: PlayerButtonProps & { focused: boolean }) {
  const p = useFocusProgress(props.focused);
  const press = usePressProgress();
  const lift = useAnimatedStyle(() => ({ transform: [{ scale: (1 + LIFT * p.value) * pressScale(press ? press.value : 0) }] }));
  return <Animated.View style={lift}><Face {...props} /></Animated.View>;
}

function Face({ icon, text, floating = false, countdown, focused }: PlayerButtonProps & { focused: boolean }) {
  const height = floating ? CORNER_BUTTON : CONTROLS_HEIGHT;
  const round = { borderRadius: height / 2, borderCurve: "circular" as const };
  const color = focused ? FOCUS_INK : PLAYER.ink;
  const ground = focused ? FOCUS_WHITE : floating ? FLOATING : undefined;
  return (
    <View style={[styles.face, round, text ? styles.labelled : { width: height }, { height, backgroundColor: ground }]}>
      {/* Plein pour ce qui agit sur la lecture, au trait pour ce qui ouvre un volet. */}
      {icon ? <Icon name={icon} size={text ? 34 : 36} color={color} filled={!text || floating} /> : null}
      {text ? <Text style={[styles.label, !floating && styles.tight, { color }]} numberOfLines={1}>{text}</Text> : null}
      {countdown ? (
        <View pointerEvents="none" style={[StyleSheet.absoluteFill, round, styles.clip]}>
          <CountdownLine remaining={countdown.remaining} total={countdown.total} />
        </View>
      ) : null}
    </View>
  );
}

const styles = StyleSheet.create({
  face: { flexDirection: "row", alignItems: "center", justifyContent: "center", gap: 14 },
  labelled: { paddingHorizontal: 34 },
  label: { ...fonts.text[650], fontSize: 28 },
  // La boîte d'un texte s'arrondit au point du dessus : dans la rangée, ce point se rend, sinon il pousse les autres.
  tight: { marginRight: -1 },
  clip: { overflow: "hidden" },
});
