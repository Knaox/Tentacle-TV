import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { Easing, interpolateColor, useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { BrandMark } from "../../brand/BrandMark";
import { ActivitySpinner } from "../../controls/ActivitySpinner";
import { RENDER } from "../../render/renderProfile";
import { useSkin } from "../../skin/SkinProvider";
import { text } from "../../theme/tokens";
import { CSS_EASE, OPENING, OPENING_EASE } from "./openingTiming";

/**
 * L'OUVERTURE de l'app (artefact « Mue TV », page 01) : la mascotte arrive, le
 * nom paraît dessous, puis tout s'efface sur la page suivante, déjà posée
 * derrière. Une illustration de démarrage, comme `BootView`. Là où rien ne se
 * déplace (`RENDER.travel` faux : Android TV), la mascotte paraît en fondu, à sa
 * taille.
 *
 * Le budget de rendu : trois dessins (le fond, la mascotte, le nom), chacun fait
 * UNE fois, à sa taille ; rien ne grandit au-delà d'elle, rien ne rogne. Les
 * opacités se multiplient dans chaque dessin (`needsOffscreenAlphaCompositing`)
 * au lieu de demander une surface plein écran pour le fondu.
 *
 * `from` : la couleur de l'écran de lancement. Le fond en part et rejoint celui
 * des pages avec la mascotte : aucun éclair entre les deux.
 */
export interface OpeningViewProps {
  /** Les ms écoulées (`OPENING`). */
  scene: SharedValue<number>;
  /** L'effacement : 0, l'ouverture ; 1, la page seule. */
  leave: SharedValue<number>;
  from: string;
  /** La page tarde : un indicateur, sous le nom. */
  waiting?: boolean;
}

const arrive = Easing.bezierFn(...OPENING_EASE);
const fade = Easing.bezierFn(...CSS_EASE);
const SIZE = 430;

export const OpeningView = memo(function OpeningView({ scene, leave, from, waiting = false }: OpeningViewProps) {
  const { bg, ink, ink2 } = useSkin();
  const root = useAnimatedStyle(() => ({
    opacity: 1 - leave.value,
    backgroundColor: interpolateColor(arrive(Math.min(1, scene.value / OPENING.mascotMs)), [0, 1], [from, bg]),
  }));
  const mascot = useAnimatedStyle(() => {
    const p = arrive(Math.min(1, scene.value / OPENING.mascotMs));
    return !RENDER.travel ? { opacity: p } : { opacity: p, transform: [{ scale: OPENING.mascotFrom + (1 - OPENING.mascotFrom) * p }] };
  });
  const name = useAnimatedStyle(() => ({ opacity: fade(Math.min(1, Math.max(0, (scene.value - OPENING.nameAt) / OPENING.nameMs))) }));
  return (
    <Animated.View needsOffscreenAlphaCompositing={false} pointerEvents="none" style={[styles.root, root]}>
      <Animated.View needsOffscreenAlphaCompositing={false} style={mascot}>
        <BrandMark size={SIZE} />
      </Animated.View>
      <Animated.Text style={[text.d2, styles.name, { color: ink }, name]}>Tentacle TV</Animated.Text>
      {waiting ? (
        <View style={styles.waiting}>
          <ActivitySpinner size="large" color={ink2} />
        </View>
      ) : null}
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  root: { ...StyleSheet.absoluteFillObject, alignItems: "center", justifyContent: "center" },
  // 30 sous la mascotte, moins ce que la boîte du titre déborde de ses lettres (`tokens`, `title`).
  name: { marginTop: 30 + text.d2.marginVertical },
  // Hors du bloc centré : la mascotte ne bouge pas quand il paraît.
  waiting: { position: "absolute", bottom: 150, left: 0, right: 0, alignItems: "center" },
});
