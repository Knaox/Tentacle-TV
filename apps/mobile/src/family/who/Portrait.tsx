import { memo } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import Animated from "react-native-reanimated";
import { Image } from "expo-image";
import { LinearGradient } from "expo-linear-gradient";
import type { WhoTile } from "@tentacle-tv/core/generated/WhoTile";
import { TITLE_FAMILY } from "@/kit/text/type";
import { faceSource } from "../face/faceSource";
import { initialOf } from "../face/initial";

interface PortraitProps {
  tile: Pick<WhoTile, "name" | "portraitUrl" | "colorStops" | "signedOut">;
  /** Où regarder dans l'image, en parts. */
  focus: { x: number; y: number };
  /** Le petit côté de la boîte : l'initiale s'y mesure. */
  room: number;
  /** Où se tient l'initiale : à côté du nom dans une bande, au centre partout ailleurs. */
  place?: StyleProp<ViewStyle>;
}

const percent = (part: number) => `${Math.round(part * 100)}%` as const;
/** Un compte déconnecté d'ici : ni ses couleurs, ni son visage à pleine voix. */
const GONE = ["#3d3943", "#26232b"] as const;

/** Un profil en grand : sa photo, bord à bord ; sans photo, son initiale à l'affiche sur le dégradé de sa couleur. */
export const Portrait = memo(function Portrait({ tile, focus, room, place }: PortraitProps) {
  const size = Math.round(room * 0.9);
  return (
    <View style={StyleSheet.absoluteFill} accessible={false} importantForAccessibility="no-hide-descendants" accessibilityElementsHidden>
      <LinearGradient colors={tile.signedOut ? [...GONE] : [...tile.colorStops]} start={{ x: 0.1, y: 0 }} end={{ x: 0.9, y: 1 }} style={[StyleSheet.absoluteFill, st.center]}>
        {/* L'initiale est dessous : elle se voit tant que la photo n'est pas là, et si elle ne vient jamais. */}
        <Animated.View style={place}>
          <Animated.Text allowFontScaling={false} style={[st.initial, { fontSize: size, lineHeight: Math.round(size * 1.24) }]}>{initialOf(tile.name)}</Animated.Text>
        </Animated.View>
      </LinearGradient>
      {tile.portraitUrl ? (
        <Image
          source={faceSource(tile.portraitUrl)} style={[StyleSheet.absoluteFill, tile.signedOut && st.faint]} contentFit="cover"
          contentPosition={{ left: percent(focus.x), top: percent(focus.y) }} transition={160} priority="high" accessible={false}
        />
      ) : null}
    </View>
  );
});

const st = StyleSheet.create({
  center: { alignItems: "center", justifyContent: "center", overflow: "hidden" },
  initial: { fontFamily: TITLE_FAMILY.large, color: "rgba(255, 255, 255, 0.92)", includeFontPadding: false },
  faint: { opacity: 0.28 },
});
