import { memo, useMemo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import type { OpenCardMetrics } from "@tentacle-tv/tv-core";
import { SoftGradient } from "../background/SoftGradient";
import { FocusSheen } from "../cards/CardFocusDressing";
import type { CardModel } from "../cards/cardTypes";
import { useStageShown } from "../cards/trailerPreviewPort";
import { skinOfPalette } from "../skin/artworkSkin";
import { FOCUS_WHITE, skinColors } from "../skin/skin";
import { SkinProvider } from "../skin/SkinProvider";
import { text } from "../theme/tokens";
import { OpenFlap } from "./OpenFlap";
import { OpenFrame } from "./OpenFrame";
import { OpenPoster } from "./OpenPoster";

/**
 * La carte OUVERTE (tv-core `cards/openCard.ts`) : du 16:9 à la hauteur de
 * l'affiche — l'affiche reste à gauche, à sa place, et le rabat (`OpenFlap`)
 * paraît à sa droite, dans la couleur du film (`skinOfPalette`). Le focus se
 * dit par le cadre blanc, qui s'écarte avec elle (`OpenFrame`).
 *
 * Elle s'ouvre par deux translations opposées : le bord qui rogne glisse vers
 * la droite pendant que son contenu reste immobile — la largeur ne s'anime
 * jamais, rien ne se remet en page. `open` : 0 → 1.
 *
 * Dessinée SOUS la cible de la carte (`CardShell`) : rien ne recouvre une
 * cible. `watch` (0 → 1) l'efface quand la bande-annonce se montre : la vidéo,
 * posée DERRIÈRE la page au même endroit (`PreviewStage`), se voit à travers.
 * Le cadre reste, et le TITRE s'écrit en bas à gauche, sous un voile : on sait
 * ce qu'on regarde.
 */

/** La part de l'ouverture avant que le rabat ne commence à paraître. */
const FLAP_FROM = 0.25;

/** Le voile sous le titre, pendant la vidéo : sa hauteur et son noir (`.trl span`). */
const WATCH = { height: 158, colors: ["rgba(10, 10, 12, 0)", "rgba(10, 10, 12, 0.88)"] };

export const OpenVisual = memo(function OpenVisual({ card, metrics, open, watch, focused, okHint, hold }: {
  card: CardModel;
  metrics: OpenCardMetrics;
  open: SharedValue<number>;
  watch: SharedValue<number>;
  focused: boolean;
  okHint?: string;
  hold: boolean;
}) {
  const { openWidth: width, height, posterWidth, openRadius: radius } = metrics;
  const delta = width - posterWidth;
  const skin = useMemo(() => skinOfPalette(card.palette), [card.palette]);
  // La face ne s'efface que là où la scène montre sa vidéo : la scène coupée, elle revient à la même image.
  const stage = useStageShown(1);
  const face = useAnimatedStyle(() => ({ opacity: 1 - watch.value * stage.value }));
  const edge = useAnimatedStyle(() => ({ transform: [{ translateX: -delta * (1 - open.value) }] }));
  const still = useAnimatedStyle(() => ({ transform: [{ translateX: delta * (1 - open.value) }] }));
  const flap = useAnimatedStyle(() => ({ opacity: Math.max(0, (open.value - FLAP_FROM) / (1 - FLAP_FROM)) }));
  const watched = useAnimatedStyle(() => ({ opacity: open.value * watch.value * stage.value }));
  const round = { borderRadius: radius };
  return (
    <SkinProvider skin={skin}>
      <View pointerEvents="none" style={[styles.anchor, { width, height }]}>
        <Animated.View style={[StyleSheet.absoluteFill, face]}>
          <Animated.View style={[StyleSheet.absoluteFill, styles.clip, round, edge]}>
            <Animated.View style={[StyleSheet.absoluteFill, styles.clip, round, { backgroundColor: skinColors(skin).bg2 }, still]}>
              <View style={[styles.poster, { width: posterWidth, height }]}>
                <OpenPoster card={card} width={posterWidth} height={height} focused={focused} />
              </View>
              <Animated.View style={[styles.flap, { left: posterWidth }, flap]}>
                <OpenFlap card={card} width={delta} height={height} focused={focused} okHint={okHint} hold={hold} />
              </Animated.View>
              {focused ? <FocusSheen width={width} height={height} /> : null}
            </Animated.View>
          </Animated.View>
        </Animated.View>
        <Animated.View style={[StyleSheet.absoluteFill, styles.clip, round, watched]}>
          <View style={[styles.veil, { width }]}>
            <SoftGradient width={width} height={WATCH.height} colors={WATCH.colors} />
          </View>
          <Text style={[text.d3, styles.watched, { maxWidth: width - 56 }]} numberOfLines={1}>{card.title}</Text>
        </Animated.View>
        {focused ? <OpenFrame metrics={metrics} open={open} /> : null}
      </View>
    </SkinProvider>
  );
});

const styles = StyleSheet.create({
  anchor: { position: "absolute", left: 0, top: 0 },
  clip: { overflow: "hidden" },
  poster: { position: "absolute", left: 0, top: 0, overflow: "hidden" },
  flap: { position: "absolute", top: 0 },
  veil: { position: "absolute", left: 0, bottom: 0, height: WATCH.height },
  watched: { position: "absolute", left: 28, bottom: 24, color: FOCUS_WHITE },
});
