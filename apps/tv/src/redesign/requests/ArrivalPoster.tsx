import { memo, useCallback, useState } from "react";
import { Image, StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import { colorFraction } from "@tentacle-tv/tv-core";
import { GreyscaleImage } from "../cards/GreyscaleImage";
import { NativeDesaturate } from "../cards/nativeDesaturate";
import { Icon } from "../icons/Icon";
import { motionTo } from "../motion/motion";
import { useSkin } from "../skin/SkinProvider";
import { DisplayTitle } from "../text/DisplayTitle";
import { scrim } from "../theme/tokens";
import type { ArrivalModel } from "./arrivalTypes";
import { useArrivalPercent } from "./useArrivalPercent";

/**
 * L'affiche d'une demande, en GRAND : grise et assombrie, elle reprend sa
 * couleur de bas en haut, au prorata de l'avancement — ce qui est arrivé est
 * en couleur, le reste attend (`colorFraction`, tv-core). C'est la même
 * mesure que le camembert des petites affiches (`ArrivalArtwork`), dite sans
 * signe : la ligne à côté écrit le pour cent.
 *
 * Le gris est celui du GPU (`NativeDesaturate`), posé sur l'image du fond ; la
 * part en couleur est la même image, rognée. Un pas d'avancement ne change
 * que la hauteur de cette part : rien ne s'anime entre deux lectures.
 */

export interface ArrivalPosterProps {
  uri: string | null;
  /** Écrit dans le cadre d'un titre sans affiche : jamais un cadre vide. */
  title: string;
  width: number;
  height: number;
  radius: number;
  arrival: ArrivalModel;
}

export const ArrivalPoster = memo(function ArrivalPoster({ uri: poster, title, width, height, radius, arrival }: ArrivalPosterProps) {
  const { bg2, ink2 } = useSkin();
  const [unread, setUnread] = useState(false);
  const uri = unread ? null : poster;
  const onError = useCallback(() => setUnread(true), []);
  const percent = useArrivalPercent(arrival);
  const coloured = Math.round(height * colorFraction(arrival.state, percent));
  const shown = useSharedValue(0);
  const appear = useAnimatedStyle(() => ({ opacity: shown.value }));
  const onLoad = useCallback(() => {
    shown.value = motionTo(1, "imageIn");
  }, [shown]);
  const size = { width, height };
  return (
    <View pointerEvents="none" style={[size, styles.frame, { borderRadius: radius, backgroundColor: bg2 }]}>
      {uri ? (
        // Le fond gris et la part en couleur dans le même groupe : ils paraissent ensemble.
        <Animated.View style={[StyleSheet.absoluteFill, appear]}>
          {NativeDesaturate ? (
            <>
              <Image source={{ uri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} onLoad={onLoad} onError={onError} />
              <NativeDesaturate pointerEvents="none" style={StyleSheet.absoluteFill} />
            </>
          ) : (
            <GreyscaleImage uri={uri} width={width} height={height} onError={onError} />
          )}
          <View style={[StyleSheet.absoluteFill, styles.dim]} />
          <View style={[styles.coloured, { height: coloured }]}>
            <Image source={{ uri }} style={[styles.whole, size]} resizeMode="cover" fadeDuration={0} onLoad={onLoad} />
          </View>
        </Animated.View>
      ) : (
        <View style={styles.nameless}>
          <Icon name="film" size={64} color={ink2} />
          <DisplayTitle width={width - 2 * NAME_PAD} max={72} lines={4}>{title}</DisplayTitle>
        </View>
      )}
    </View>
  );
});

const NAME_PAD = 48;

const styles = StyleSheet.create({
  nameless: { flex: 1, justifyContent: "flex-end", gap: 24, padding: NAME_PAD },
  frame: { overflow: "hidden" },
  dim: { backgroundColor: scrim(0.45) },
  coloured: { position: "absolute", left: 0, right: 0, bottom: 0, overflow: "hidden" },
  whole: { position: "absolute", left: 0, bottom: 0 },
});
