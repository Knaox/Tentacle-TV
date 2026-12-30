import { memo, useMemo, useState } from "react";
import { StyleSheet } from "react-native";
import Animated, { useAnimatedStyle, useDerivedValue } from "react-native-reanimated";
import { SoftGradient, STAGE_SIZE } from "../../background/SoftGradient";
import { useMotion } from "../../motion/useMotion";
import { useSkin } from "../../skin/SkinProvider";
import { panelWidths, STAGE_WIDTH } from "./panelLayout";
import { ProfileName } from "./ProfileName";
import { ProfilePortrait } from "./ProfilePortrait";
import type { ProfileTileModel } from "./profilesTypes";
import { edgeAt, type PanelEdges } from "./usePanelEdges";

/**
 * Un profil de « Qui regarde ? » : son portrait PLEIN CADRE, d'un bord à
 * l'autre de l'écran en hauteur, et son nom au pied. Désigné, il s'élargit et
 * s'éclaire, son nom grandit ; les autres se resserrent, à demi dans la pénombre.
 *
 * Rien que des transformations : chaque portrait est posé PAR-DESSUS le
 * précédent et glisse jusqu'à sa frontière gauche ; le suivant le recouvre à
 * sa droite. Aucune largeur ne s'anime, et la pénombre est un aplat de la
 * couleur du fond, pas une opacité de groupe.
 */

const PORTRAIT = STAGE_SIZE.height;
/** Au-delà de la largeur visible : ce que le ressort dépasse, sous le voisin. */
const SPARE = 40;
/** Le pied du portrait s'assombrit sous le nom. */
const SHADE_TOP = STAGE_SIZE.height * 0.52;
const SHADE = ["rgba(12, 6, 22, 0)", "rgba(12, 6, 22, 0.92)"];
/** Ce qui n'est pas désigné : à demi. */
const DIM = 0.5;

export const ProfilePanel = memo(function ProfilePanel({ model, index, count, edges, lit, whole, hint }: {
  model: ProfileTileModel;
  index: number;
  count: number;
  edges: PanelEdges;
  /** Désigné, ou choisi : en pleine lumière. */
  lit: boolean;
  /** Choisi : il va prendre tout l'écran. */
  whole: boolean;
  hint?: string;
}) {
  const skin = useSkin();
  const light = useMotion(lit, "recede");
  const visible = useDerivedValue(() => edgeAt(edges, index + 1) - edgeAt(edges, index));
  const place = useAnimatedStyle(() => ({ transform: [{ translateX: edgeAt(edges, index) }] }));
  const image = useAnimatedStyle(() => ({
    transform: [{ translateX: (visible.value - PORTRAIT) / 2 }, { scale: Math.max(1, visible.value / PORTRAIT) }],
  }));
  const dim = useAnimatedStyle(() => ({ opacity: DIM * (1 - light.value) }));
  // Choisi une fois, il garde sa pleine largeur : refusé, il se retire sans découvrir le fond à sa droite.
  const [wide, setWide] = useState(whole);
  if (whole && !wide) setWide(true);
  const width = wide ? STAGE_WIDTH : Math.min(STAGE_WIDTH, panelWidths(count).lit + SPARE);
  const { id, name, color, avatarUri } = model;
  const subject = useMemo(() => ({ id, name, color, uri: avatarUri }), [id, name, color, avatarUri]);
  return (
    <Animated.View pointerEvents="none" style={[styles.panel, { width, backgroundColor: skin.bg }, place]}>
      <Animated.View style={[styles.image, image]}>
        <ProfilePortrait subject={subject} width={PORTRAIT} height={PORTRAIT} />
      </Animated.View>
      <SoftGradient width={width} height={STAGE_SIZE.height - SHADE_TOP} colors={SHADE} style={styles.shade} />
      <ProfileName model={model} count={count} lit={lit} width={visible} hint={hint} />
      <Animated.View style={[StyleSheet.absoluteFill, { backgroundColor: skin.bg }, dim]} />
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  panel: { position: "absolute", left: 0, top: 0, height: STAGE_SIZE.height, overflow: "hidden" },
  image: { position: "absolute", left: 0, top: 0, width: PORTRAIT, height: PORTRAIT, transformOrigin: "50% 30%" },
  shade: { top: SHADE_TOP },
});
