import { memo, useCallback, useState, type ComponentProps, type ReactNode } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import { GestureDetector } from "react-native-gesture-handler";
import Animated from "react-native-reanimated";

import { Icon, type IconName } from "../icons/Icon";
import { Txt } from "../text/Txt";
import { COLUMN } from "../shell/columnGeometry";
import { useGutters, useSkin } from "../theme";
import { ActionGradient } from "./SkinGradient";

type AnyGesture = ComponentProps<typeof GestureDetector>["gesture"];
type Moving = StyleProp<ViewStyle>;

export interface SwipeRowProps {
  /** Ce que rend `useSwipeRow` (`kit/motion`) : le geste, le mouvement de la ligne, l'apparition de chaque côté. */
  swipe: { gesture: AnyGesture; style: Moving; leftStyle: Moving; rightStyle: Moving; secondStyle?: Moving };
  /** Ce qui se découvre en glissant vers la droite (reprendre), et vers la gauche (retirer). */
  leftIcon?: IconName;
  rightIcon?: IconName;
  /** Le geste en un mot, sous son icône : pour ceux qu'une icône ne dit pas. */
  leftWord?: string;
  rightWord?: string;
  /** Le second geste vers la droite (`onRightFar`) : passé son palier, il recouvre le premier, d'une autre couleur. */
  leftFar?: { icon: IconName; word: string };
  /** Vers la gauche, un retrait est rouge ; un geste qui n'enlève rien (`keeps`) prend la couleur du second. */
  rightKeeps?: boolean;
  /** Posée sur un verre (une feuille) : elle n'a pas de fond, et ce qu'elle découvre la SUIT au lieu d'attendre dessous. */
  clear?: boolean;
  children: ReactNode;
}

/**
 * Une ligne qui se glisse, d'un bord à l'autre de l'écran. Ce geste double toujours un bouton ou une feuille : personne
 * n'est obligé de le deviner. Le mouvement vient de `kit/motion` ; ici, le dessin.
 */
export const SwipeRow = memo(function SwipeRow({
  swipe, leftIcon = "play-fill", rightIcon = "trash-regular", leftWord, rightWord, leftFar, rightKeeps = false, clear, children,
}: SwipeRowProps) {
  const { styles } = useSkin();
  const gutters = useGutters();
  const { right } = gutters;
  // D'un bord à l'autre de ce qu'on VOIT : sur tablette, la marge de gauche compte aussi la colonne de verre, et ce que la ligne
  // découvre passait dessous.
  const left = Math.min(gutters.left, COLUMN.gutter);
  // Les deux côtés ne se dessinent qu'une fois le doigt posé : une liste qui s'ouvre n'a pas à peindre deux dégradés par ligne.
  const [touched, setTouched] = useState(false);
  const wake = useCallback(() => setTouched(true), []);
  const sides = touched ? (
    <>
      <Animated.View pointerEvents="none" style={[st.side, st.left, clear && st.beforeRow, swipe.leftStyle]}>
        {/* Deux gestes du même côté : chacun SA couleur, la même sur toutes les peaux, pour ne jamais se confondre. */}
        {leftFar ? <View style={[StyleSheet.absoluteFill, st.first]} /> : <ActionGradient />}
        <Said icon={leftIcon} word={leftWord} />
        {leftFar ? (
          <Animated.View style={[StyleSheet.absoluteFill, st.over, st.second, swipe.secondStyle]}><Said icon={leftFar.icon} word={leftFar.word} /></Animated.View>
        ) : null}
      </Animated.View>
      <Animated.View pointerEvents="none" style={[st.side, st.right, clear && st.afterRow, swipe.rightStyle]}>
        <View style={[StyleSheet.absoluteFill, rightKeeps ? st.second : st.removes]} />
        <Said icon={rightIcon} word={rightWord} />
      </Animated.View>
    </>
  ) : null;
  return (
    <View onTouchStart={wake} style={[st.swipe, { marginLeft: -left, marginRight: -right }]}>
      {clear ? null : sides}
      <GestureDetector gesture={swipe.gesture}>
        <Animated.View style={[{ paddingLeft: left, paddingRight: right }, swipe.style, clear ? null : styles.fill.bg]}>
          {clear ? sides : null}
          {children}
        </Animated.View>
      </GestureDetector>
    </View>
  );
});

/** Ce qui se découvre : l'icône, et son mot dessous. Le lecteur d'écran a les mêmes gestes, par leur nom (actions de la ligne). */
function Said({ icon, word }: { icon: IconName; word?: string }) {
  if (!word) return <Icon name={icon} size={22} color="#ffffff" />;
  return (
    <View style={st.said}>
      <Icon name={icon} size={20} color="#ffffff" />
      <Txt kind="cardNote" color="#ffffff" lines={1} maxFontSizeMultiplier={1.15} style={st.word}>{word}</Txt>
    </View>
  );
}

export interface OrderRowProps {
  /** Ce que rend `useDragOrder` pour cette ligne. */
  drag: { gesture: AnyGesture; style: Moving };
  /** Tenue par le doigt : elle se soulève. */
  lifted?: boolean;
  /** « Déplacer Spring » : le nom de la poignée. */
  handleLabel: string;
  /** Pour ranger sans glisser : VoiceOver propose « monter » et « descendre ». */
  onNudge?: (by: -1 | 1) => void;
  nudgeLabels?: { up: string; down: string };
  children: ReactNode;
}

/** Une ligne qu'on range : la poignée seule prend le doigt, le reste laisse défiler. */
export const OrderRow = memo(function OrderRow({ drag, lifted = false, handleLabel, onNudge, nudgeLabels, children }: OrderRowProps) {
  const { styles } = useSkin();
  return (
    <Animated.View style={[st.order, lifted && st.lifted, drag.style]}>
      {lifted ? <Animated.View style={[StyleSheet.absoluteFill, st.liftedGround, styles.fill.bg2]} /> : null}
      <GestureDetector gesture={drag.gesture}>
        <View
          accessible accessibilityRole="adjustable" accessibilityLabel={handleLabel} style={st.handle}
          accessibilityActions={onNudge && nudgeLabels ? [{ name: "up", label: nudgeLabels.up }, { name: "down", label: nudgeLabels.down }] : undefined}
          onAccessibilityAction={(event) => onNudge?.(event.nativeEvent.actionName === "up" ? -1 : 1)}
        >
          <Icon name="dots_six_vertical-regular" size={21} tone="ink3" />
        </View>
      </GestureDetector>
      <View style={st.grow}>{children}</View>
    </Animated.View>
  );
});

const st = StyleSheet.create({
  swipe: { overflow: "hidden" },
  side: { position: "absolute", top: 0, bottom: 0, width: "50%", justifyContent: "center", paddingHorizontal: 26 },
  // Le rouge d'un retrait, le violet et le rose de la marque : les mêmes sur toutes les peaux, et le blanc s'y lit.
  removes: { backgroundColor: "#c3203c" },
  first: { backgroundColor: "#7c3aed" },
  second: { backgroundColor: "#c81e6b" },
  said: { alignItems: "center", gap: 2, marginHorizontal: -8 },
  word: { fontFamily: "Figtree-W600" },
  left: { left: 0, alignItems: "flex-start" },
  right: { right: 0, alignItems: "flex-end" },
  over: { justifyContent: "center", alignItems: "flex-start", paddingHorizontal: 26 },
  // Accolés à la ligne, l'icône de son côté ; deux fois sa largeur : elle part jusqu'au bout sans laisser de trou derrière.
  beforeRow: { left: "-200%", width: "200%", alignItems: "flex-end" },
  afterRow: { right: "-200%", width: "200%", alignItems: "flex-start" },
  order: { flexDirection: "row", alignItems: "center" },
  lifted: { zIndex: 3, marginHorizontal: -10, paddingHorizontal: 10 },
  liftedGround: { borderRadius: 14, boxShadow: "0px 16px 40px -12px rgba(0, 0, 0, 0.7)" },
  handle: { width: 44, height: 44, marginLeft: -12, alignItems: "center", justifyContent: "center" },
  grow: { flex: 1 },
});
