import { memo, useCallback, useLayoutEffect, useState, type ReactNode } from "react";
import { Image, StyleSheet, type ImageStyle } from "react-native";
import Animated, { Easing, runOnJS, useAnimatedStyle, useSharedValue, withTiming, type SharedValue } from "react-native-reanimated";
import { flightPose, type FlightBox } from "@tentacle-tv/tv-core";
import type { SceneDrift } from "../hero/sceneLayout";
import { FLY, FLY_MS, driftAt, thicken } from "./arrivalCurves";
import type { Flight } from "./flight";
import { springAt } from "./spring";

/** L'image d'une carte EN VOL, qui devient celle de la page (`ArrivalPage`) : son cadre, elle, l'image de la page dessus, et le voile. */
export const Flying = memo(function Flying({ flight, imageUri, art, imagePlace, drift, away, veil, onLanded }: {
  flight: Flight;
  imageUri?: string | null;
  art: FlightBox;
  imagePlace?: ImageStyle;
  drift: SceneDrift | null;
  away: SharedValue<number>;
  veil?: ReactNode;
  onLanded: () => void;
}) {
  const at = useSharedValue(0);
  // Le départ et l'arrivée sont ceux du décollage : rien ne les change en vol.
  const [{ pose, place }] = useState(() => ({ pose: flightPose(flight, art), place: art }));
  useLayoutEffect(() => {
    at.value = withTiming(FLY_MS, { duration: FLY_MS, easing: Easing.linear }, (finished) => {
      "worklet";
      if (finished) runOnJS(onLanded)();
    });
  }, [at, onLanded]);
  const { width, height } = place;
  // Le cadre qui coupe, à la taille de ce qu'on voit…
  const frame = useAnimatedStyle(() => {
    const p = springAt(at.value, FLY.response, FLY.dampingFraction);
    const scale = pose.scale + (1 - pose.scale) * p;
    const [cx, cy] = [(scale * (width - 2 * pose.cutX * (1 - p))) / width, (scale * (height - 2 * pose.cutY * (1 - p))) / height];
    return { transform: [{ translateX: pose.dx * (1 - p) }, { translateY: pose.dy * (1 - p) }, { scaleX: cx }, { scaleY: cy }] };
  });
  // …et l'image, qui défait son étirement : elle ne garde que l'agrandissement.
  const inside = useAnimatedStyle(() => {
    const p = springAt(at.value, FLY.response, FLY.dampingFraction);
    return { transform: [{ scaleX: width / (width - 2 * pose.cutX * (1 - p)) }, { scaleY: height / (height - 2 * pose.cutY * (1 - p)) }] };
  });
  // L'image de la CARTE, telle qu'on l'y voyait : une affiche entière, pas le gros plan de son milieu que donnerait le
  // cadre large de la fiche. Elle part à sa taille, puis grandit juste assez pour couvrir ce que le cadre découvre.
  const [seenX, seenY] = [width - 2 * pose.cutX, height - 2 * pose.cutY];
  const growing = useAnimatedStyle(() => {
    const p = springAt(at.value, FLY.response, FLY.dampingFraction);
    return { transform: [{ scale: Math.max((width - 2 * pose.cutX * (1 - p)) / seenX, (height - 2 * pose.cutY * (1 - p)) / seenY) }] };
  });
  const ownImage = imageUri === flight.uri;
  // La dérive est celle de l'image de la page seule : son voile ne dérive pas, celle de la carte non plus.
  const drifting = useAnimatedStyle(() => ({ transform: drift ? driftAt(away.value, drift, width) : [] }));
  const shade = useSharedValue(0);
  useLayoutEffect(() => {
    shade.value = thicken();
  }, [shade]);
  const shaded = useAnimatedStyle(() => ({ opacity: shade.value }));
  return (
    <Animated.View pointerEvents="none" style={[styles.flying, { left: place.x, top: place.y, width, height }, frame]}>
      <Animated.View style={[StyleSheet.absoluteFill, inside]}>
        {ownImage ? null : (
          <Animated.Image
            source={{ uri: flight.uri }}
            style={[styles.card, { left: pose.cutX, top: pose.cutY, width: seenX, height: seenY }, growing]}
            resizeMode="cover"
            fadeDuration={0}
          />
        )}
        <Animated.View style={[StyleSheet.absoluteFill, drifting]}>
          {ownImage ? <Image source={{ uri: flight.uri }} style={[StyleSheet.absoluteFill, imagePlace]} resizeMode="cover" fadeDuration={0} /> : null}
          {imageUri && !ownImage ? <Over uri={imageUri} place={imagePlace} /> : null}
        </Animated.View>
        {veil ? <Animated.View needsOffscreenAlphaCompositing={false} style={[StyleSheet.absoluteFill, shaded]}>{veil}</Animated.View> : null}
      </Animated.View>
    </Animated.View>
  );
});

/** L'image de la page, sur celle de la carte : en fondu, une fois chargée. */
function Over({ uri, place }: { uri: string; place?: ImageStyle }) {
  const shown = useSharedValue(0);
  const style = useAnimatedStyle(() => ({ opacity: shown.value }));
  const onLoad = useCallback(() => {
    shown.value = withTiming(1, { duration: 120, easing: Easing.out(Easing.quad) });
  }, [shown]);
  return (
    <Animated.View needsOffscreenAlphaCompositing={false} style={[StyleSheet.absoluteFill, style]}>
      <Image source={{ uri }} style={[StyleSheet.absoluteFill, place]} resizeMode="cover" fadeDuration={0} onLoad={onLoad} />
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  flying: { position: "absolute", overflow: "hidden" },
  card: { position: "absolute" },
});
