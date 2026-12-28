import { Children, memo, type ReactNode } from "react";
import { StyleSheet, useWindowDimensions, View, type StyleProp, type ViewStyle } from "react-native";
import Animated from "react-native-reanimated";

import { Icon, type IconName } from "../icons/Icon";
import { Txt } from "../text/Txt";
import type { TextKind } from "../text/type";
import { useSkin, type TextRole } from "../theme";
import { Fade } from "./Fade";
import { Glass } from "./Glass";
import { OFF } from "./measures";
import { Press, reach } from "./Press";
import { ActionGradient } from "./SkinGradient";
import { Spinner } from "./Waiting";

/**
 * `action` : LE geste d'un écran, en dégradé — un seul. `plain` : les autres. `glass` : posé sur une image. `quiet` : sans
 * fond, au milieu d'un texte. `white` : le geste d'un lecteur.
 */
export type ButtonKind = "action" | "plain" | "glass" | "quiet" | "white";
/** 50, 56 pour le geste d'une fiche, 36 dans une barre d'outils (44 sous le doigt). */
export type ButtonSize = "normal" | "big" | "small";

const HEIGHT = { normal: 50, big: 56, small: 36 } as const;
const PAD = { normal: 22, big: 24, small: 15 } as const;
const TEXT: Record<ButtonSize, TextKind> = { normal: "button", big: "buttonBig", small: "buttonSmall" };
const ICON = { normal: 20, big: 21, small: 16 } as const;

/** L'encre qui se lit sur chaque fond ; celle du bouton blanc ne suit pas la peau. */
export function inkOf(kind: ButtonKind): { tone: TextRole; color?: string } {
  if (kind === "action") return { tone: "onAction" };
  if (kind === "white") return { tone: "ink", color: "#141018" };
  return { tone: "ink" };
}

/** Le fond d'un bouton, selon son genre. */
export function ButtonFill({ kind, radius }: { kind: ButtonKind; radius: number }) {
  const { styles } = useSkin();
  const shape = [StyleSheet.absoluteFill, { borderRadius: radius }];
  switch (kind) {
    case "action": return <ActionGradient style={{ borderRadius: radius }} />;
    case "glass": return <Glass radius={radius} interactive />;
    case "white": return <View style={[shape, st.white]} />;
    case "plain": return <Animated.View style={[shape, styles.fill.fill2]} />;
    case "quiet": return null;
  }
}

/** Ce qui reste du fond quand il est éteint. Le verre et le bouton sans fond gardent le leur : leur libellé suffit à le dire. */
const FILL_OFF: Record<ButtonKind, number> = { action: OFF.wash, plain: OFF.fill, white: OFF.white, glass: 1, quiet: 1 };

interface ButtonFaceProps {
  kind: ButtonKind;
  radius: number;
  disabled?: boolean;
  /** Les marges du bouton : le libellé éteint se pose exactement sur l'allumé. */
  pad?: number;
  children: (ink: { tone: TextRole; color?: string }) => ReactNode;
}

/**
 * Le fond d'un bouton et ce qu'il porte, allumés ou éteints. Le geste principal porte deux libellés, l'un sur l'autre : le
 * blanc s'en va avec le dégradé, celui à l'encre vient. Même place, même taille : rien ne saute.
 */
export function ButtonFace({ kind, radius, disabled, pad = 0, children }: ButtonFaceProps) {
  const ink = inkOf(kind);
  const fill = <ButtonFill kind={kind} radius={radius} />;
  return (
    <>
      {kind === "glass" ? fill : <Fade disabled={disabled} off={FILL_OFF[kind]} style={StyleSheet.absoluteFill}>{fill}</Fade>}
      <Fade disabled={disabled} off={kind === "action" ? 0 : OFF.text} style={st.face}>{children(ink)}</Fade>
      {kind === "action" && disabled !== undefined ? (
        <Fade disabled={disabled} lit={0} off={1} style={[StyleSheet.absoluteFill, st.face, { paddingHorizontal: pad }]}>{children({ tone: "ink2" })}</Fade>
      ) : null}
    </>
  );
}

export interface ButtonProps {
  children: string;
  onPress?: () => void;
  /** Le doigt se pose (`Press`). */
  onPressIn?: () => void;
  onLongPress?: () => void;
  icon?: IconName;
  kind?: ButtonKind;
  size?: ButtonSize;
  /** Toute la largeur offerte. */
  wide?: boolean;
  /** En cours : le bouton garde sa taille, ne s'appuie plus et le dit. */
  busy?: boolean;
  disabled?: boolean;
  hint?: string;
  /** Ce que lit VoiceOver, quand le libellé ne suffit pas (« Reprendre Spring »). */
  label?: string;
  /** Une pièce après le libellé : un chevron, une pastille. */
  after?: ReactNode;
  style?: StyleProp<ViewStyle>;
  testID?: string;
}

/** Texte agrandi : un libellé qui ne tient plus se tasse un peu. « Repre… » ne dit pas ce que fait le bouton. */
const FIT = { adjustsFontSizeToFit: true, minimumFontScale: 0.74 } as const;

export const Button = memo(function Button({
  children, onPress, onPressIn, onLongPress, icon, kind = "plain", size = "normal", wide, busy, disabled, hint, label, after, style, testID,
}: ButtonProps) {
  const height = HEIGHT[size];
  const tight = useWindowDimensions().fontScale > 1.05;
  return (
    <Press
      testID={testID}
      onPress={onPress}
      onPressIn={onPressIn}
      onLongPress={onLongPress}
      disabled={disabled}
      pales={false}
      busy={busy}
      label={label ?? children}
      hint={hint}
      hitSlop={reach(height)}
      style={[st.button, { height, borderRadius: height / 2, paddingHorizontal: PAD[size] }, wide && st.wide, style]}
    >
      <ButtonFace kind={kind} radius={height / 2} disabled={disabled} pad={PAD[size]}>
        {({ tone, color }) => (
          <>
            {busy ? <Spinner size={ICON[size]} tone={tone} color={color} /> : icon ? <Icon name={icon} size={ICON[size]} tone={tone} color={color} /> : null}
            <Txt kind={TEXT[size]} tone={tone} color={color} lines={1} {...(tight ? FIT : null)} style={st.label}>{children}</Txt>
            {after}
          </>
        )}
      </ButtonFace>
    </Press>
  );
});

/**
 * Des boutons côte à côte, qui se partagent la largeur. Un libellé ne se coupe pas : sur un petit écran, ou dans une langue
 * plus longue, celui qui ne tient plus passe à la ligne, entier.
 */
export function ButtonRow({ children, style }: { children: ReactNode; style?: StyleProp<ViewStyle> }) {
  return <View style={[st.row, style]}>{Children.map(children, (child) => (child ? <View style={st.cell}>{child}</View> : null))}</View>;
}

const st = StyleSheet.create({
  row: { flexDirection: "row", flexWrap: "wrap", gap: 10 },
  cell: { flexGrow: 1 },
  button: { flexDirection: "row", alignItems: "center", justifyContent: "center", gap: 9, flexShrink: 1 },
  face: { flexDirection: "row", alignItems: "center", justifyContent: "center", gap: 9, flexShrink: 1 },
  wide: { alignSelf: "stretch", width: "100%" },
  label: { flexShrink: 1 },
  white: { backgroundColor: "#ffffff" },
});
