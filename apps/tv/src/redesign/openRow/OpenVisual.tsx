import { memo, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedReaction, useAnimatedStyle, useReducedMotion, useSharedValue, type SharedValue } from "react-native-reanimated";
import type { OpenCardMetrics } from "@tentacle-tv/tv-core";
import { FocusSheen } from "../cards/CardFocusDressing";
import type { CardModel } from "../cards/cardTypes";
import { useStageShown } from "../cards/trailerPreviewPort";
import { skinOfPalette } from "../skin/artworkSkin";
import { SkinProvider, useSkinColors } from "../skin/SkinProvider";
import { OpenFlap } from "./OpenFlap";
import { flapIn } from "./openMotion";
import { OpenPoster } from "./OpenPoster";
import { TrailerCaption } from "./TrailerCaption";

/**
 * La carte OUVERTE (tv-core `cards/openCard.ts`) : du 16:9 à la hauteur de
 * l'affiche — l'affiche reste à gauche, à sa place, et le rabat (`OpenFlap`)
 * paraît à sa droite, dans la couleur du film (`skinOfPalette`).
 *
 * Elle s'ouvre par deux translations opposées : le bord qui rogne glisse vers
 * la droite pendant que son contenu reste immobile — une vue de taille FIXE,
 * jamais une découpe retaillée d'image en image (ce qui a fait tomber le
 * serveur de rendu le 30/12). `open` : 0 → 1.
 *
 * Dessinée SOUS la cible de la carte (`CardShell`) : rien ne recouvre une
 * cible. `watch` (0 → 1) l'efface quand la bande-annonce se montre : la vidéo,
 * posée DERRIÈRE la page au même endroit (`PreviewStage`), se voit à travers.
 * Restent le cadre, le TITRE en bas à gauche et le haut-parleur en face, sous un
 * voile (`.trl`) — rien d'autre.
 */

export const OpenVisual = memo(function OpenVisual({ card, metrics, open, light, watch, focused }: {
  card: CardModel;
  metrics: OpenCardMetrics;
  open: SharedValue<number>;
  /** La lumière qui passe, commencée sur l'affiche (`useSheenPass`). */
  light: SharedValue<number>;
  watch: SharedValue<number>;
  focused: boolean;
}) {
  const { openWidth: width, height, posterWidth, openRadius: radius } = metrics;
  const delta = width - posterWidth;
  const reduced = useReducedMotion();
  const skin = useMemo(() => skinOfPalette(card.palette), [card.palette]);
  const { bg2 } = useSkinColors(skin);
  // La face ne s'efface que là où la scène montre sa vidéo : la scène coupée, elle revient à la même image.
  const stage = useStageShown(1);
  const reveal = useSharedValue(0);
  useAnimatedReaction(
    () => open.value > 0,
    (opening, before) => {
      if (opening && !before) reveal.value = flapIn(reduced);
    },
    [reduced],
  );
  const face = useAnimatedStyle(() => ({ opacity: 1 - watch.value * stage.value }));
  const edge = useAnimatedStyle(() => ({ transform: [{ translateX: -delta * (1 - Math.min(1, open.value)) }] }));
  const still = useAnimatedStyle(() => ({ transform: [{ translateX: delta * (1 - Math.min(1, open.value)) }] }));
  const flap = useAnimatedStyle(() => ({ opacity: reveal.value }));
  const watched = useAnimatedStyle(() => ({ opacity: watch.value * stage.value }));
  const round = { borderRadius: radius };
  return (
    <SkinProvider skin={skin}>
      <Animated.View style={[StyleSheet.absoluteFill, face]}>
        <Animated.View style={[StyleSheet.absoluteFill, styles.clip, round, edge]}>
          <Animated.View style={[StyleSheet.absoluteFill, styles.clip, round, { backgroundColor: bg2 }, still]}>
            <View style={[styles.poster, { width: posterWidth, height }]}>
              <OpenPoster card={card} width={posterWidth} height={height} focused={focused} />
            </View>
            <Animated.View needsOffscreenAlphaCompositing={false} style={[styles.flap, { left: posterWidth }, flap]}>
              <OpenFlap card={card} width={delta} height={height} />
            </Animated.View>
            {focused ? <FocusSheen width={width} height={height} pass={light} /> : null}
          </Animated.View>
        </Animated.View>
      </Animated.View>
      <Animated.View needsOffscreenAlphaCompositing={false} style={[StyleSheet.absoluteFill, watched]}>
        <TrailerCaption title={card.title} width={width} radius={radius} />
      </Animated.View>
    </SkinProvider>
  );
});

const styles = StyleSheet.create({
  clip: { overflow: "hidden", borderCurve: "circular" },
  poster: { position: "absolute", left: 0, top: 0, overflow: "hidden" },
  flap: { position: "absolute", top: 0 },
});
