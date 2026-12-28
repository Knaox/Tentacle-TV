import { forwardRef, memo, useCallback, useEffect, useRef } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import Animated, { useAnimatedStyle, useReducedMotion, useSharedValue, withSpring } from "react-native-reanimated";

import { haptic } from "@/utils/haptics";
import { Icon, type IconName } from "../icons/Icon";
import { Txt } from "../text/Txt";
import { ButtonFace, type ButtonKind } from "./Button";
import { Press, reach } from "./Press";
import { Dot } from "./Badge";
import { Bone, Spinner } from "./Waiting";

interface RoundBase {
  /** Ce que fait le bouton : VoiceOver ne lit rien d'autre. */
  label: string;
  hint?: string;
  kind?: ButtonKind;
  /** Le diamètre : 50 d'office, 36 à 42 dans une barre, 54 sous une fiche. */
  size?: number;
  disabled?: boolean;
  style?: StyleProp<ViewStyle>;
  testID?: string;
}

const iconSize = (size: number) => (size <= 36 ? 16 : size <= 42 ? 18 : Math.round(size * 0.39));

export interface RoundButtonProps extends RoundBase {
  icon: IconName;
  onPress?: () => void;
  /** Le doigt se pose (`Press`). */
  onPressIn?: () => void;
  onLongPress?: () => void;
  /** Un point de couleur : du neuf à voir. */
  dot?: boolean;
  busy?: boolean;
}

/** Un geste réduit à son icône. Son `ref` est l'ancre d'un `Menu`. */
export const RoundButton = memo(forwardRef<View, RoundButtonProps>(function RoundButton({
  icon, label, hint, kind = "plain", size = 50, dot, busy, disabled, onPress, onPressIn, onLongPress, style, testID,
}, ref) {
  return (
    <Press
      ref={ref}
      testID={testID} label={label} hint={hint} disabled={disabled} pales={false} busy={busy}
      onPress={onPress} onPressIn={onPressIn} onLongPress={onLongPress} hitSlop={reach(size)}
      style={[st.round, { width: size, height: size, borderRadius: size / 2 }, style]}
    >
      <ButtonFace kind={kind} radius={size / 2} disabled={disabled}>
        {({ tone, color }) => (busy ? <Spinner size={iconSize(size)} tone={tone} color={color} /> : <Icon name={icon} size={iconSize(size)} tone={tone} color={color} />)}
      </ButtonFace>
      {dot ? <Dot style={st.dot} /> : null}
    </Press>
  );
}));

/** Une icône qui a deux visages : le trait au repos, le plein une fois allumée. */
export type ToggleIcon = "bookmark_simple" | "heart" | "check_circle" | "bell" | "star" | "speaker_high" | "eye" | "lock" | "push_pin" | "puzzle_piece";

export interface ToggleButtonProps extends RoundBase {
  icon: ToggleIcon;
  /** `null` : pas encore su. Le rond respire, sans dire ni oui ni non ; l'appuyer veut dire « allumé », et l'écran attend la réponse pour l'écrire. */
  on: boolean | null;
  /** Reçoit l'état voulu : l'écran l'écrit, et le remet si l'écriture échoue. */
  onChange: (on: boolean) => void;
}

/** Ma liste, favori, vu : l'icône se remplit de la couleur vive, avec un petit sursaut quand ON l'allume. */
export const ToggleButton = memo(function ToggleButton({ on, ...rest }: ToggleButtonProps) {
  return on === null ? <UnknownToggle {...rest} /> : <KnownToggle on={on} {...rest} />;
});

/** Avant la réponse : la place du rond. Un cœur vide y dirait « pas aimé », ce qu'on ne sait pas. */
function UnknownToggle({ onChange, label, hint, size = 50, disabled, style, testID }: Omit<ToggleButtonProps, "on">) {
  const ask = useCallback(() => { haptic("commit"); onChange(true); }, [onChange]);
  return (
    <Press
      testID={testID} role="switch" label={label} hint={hint} disabled={disabled} pales={false} state={UNKNOWN}
      onPress={ask} hitSlop={reach(size)} style={[st.round, { width: size, height: size, borderRadius: size / 2 }, style]}
    >
      <Bone width={size} height={size} radius={size / 2} />
    </Press>
  );
}
const UNKNOWN = { busy: true } as const;

function KnownToggle({
  icon, on, onChange, label, hint, kind = "plain", size = 50, disabled, style, testID,
}: ToggleButtonProps & { on: boolean }) {
  const toggle = useCallback(() => {
    haptic("commit");
    onChange(!on);
  }, [on, onChange]);
  return (
    <Press
      testID={testID} role="switch" label={label} hint={hint} disabled={disabled} pales={false} state={{ checked: on }}
      onPress={toggle} hitSlop={reach(size)}
      style={[st.round, { width: size, height: size, borderRadius: size / 2 }, style]}
    >
      <ButtonFace kind={kind} radius={size / 2} disabled={disabled}>
        {(ink) => <Pop on={on}><Icon name={`${icon}-${on ? "fill" : "regular"}`} size={iconSize(size)} {...(on ? { tone: "key" as const } : ink)} /></Pop>}
      </ButtonFace>
    </Press>
  );
}

/** Le sursaut d'une icône qu'on vient d'allumer. Rien au montage, rien quand elle s'éteint. */
function Pop({ on, children }: { on: boolean; children: React.ReactNode }) {
  const scale = useSharedValue(1);
  const still = useReducedMotion();
  const was = useRef(on);
  useEffect(() => {
    if (on && !was.current && !still) {
      scale.value = 0.5;
      scale.value = withSpring(1, { mass: 1, stiffness: 420, damping: 17 });
    }
    was.current = on;
  }, [on, scale, still]);
  const style = useAnimatedStyle(() => ({ transform: [{ scale: scale.value }] }));
  return <Animated.View style={style}>{children}</Animated.View>;
}

/** Un bouton rond et son nom dessous : les quatre gestes d'une fiche. */
export const NamedAction = memo(function NamedAction({ name, children }: { name: string; children: React.ReactNode }) {
  return (
    <View style={st.named}>
      {children}
      <Txt kind="cardNote" tone="ink2" center lines={2} style={st.name} accessible={false} importantForAccessibility="no">{name}</Txt>
    </View>
  );
});

/** La rangée qui les répartit. */
export function ActionRow({ children }: { children: React.ReactNode }) {
  return <View style={st.row}>{children}</View>;
}

const st = StyleSheet.create({
  round: { alignItems: "center", justifyContent: "center" },
  dot: { position: "absolute", right: 8, top: 8 },
  named: { alignItems: "center", gap: 7, width: 76 },
  name: { fontFamily: "Figtree-W600" },
  row: { flexDirection: "row", justifyContent: "space-between", marginHorizontal: 6 },
});
