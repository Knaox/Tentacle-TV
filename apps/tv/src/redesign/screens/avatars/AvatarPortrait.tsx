import { memo } from "react";
import { Image, StyleSheet, Text, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { SoftGradient, STAGE_SIZE } from "../../background/SoftGradient";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { PORTRAIT_WIDTH, PortraitFrame } from "../profiles/PortraitFrame";
import type { AvatarGalleryCharacter } from "./avatarGalleryTypes";
import { useTemperamentMotion } from "./temperamentMotion";

/**
 * Le personnage que le focus désigne, PLEIN CADRE à droite : il fait son geste
 * en arrivant ; à son pied, dans l'ombre, son nom et son histoire. Rien n'y
 * prend le focus.
 */
export const AvatarPortrait = memo(function AvatarPortrait({ character }: { character: AvatarGalleryCharacter | null }) {
  const { t } = useTranslation("avatars");
  return (
    <PortraitFrame layerKey={character?.id ?? ""} item={character} render={paint}>
      {character ? (
        <View style={styles.caption} pointerEvents="none">
          <DisplayTitle max={116} width={CAPTION} lines={1} color="#fff">{t(`characters.${character.id}.name`)}</DisplayTitle>
          <Text style={styles.story} numberOfLines={3}>{t(`characters.${character.id}.story`)}</Text>
        </View>
      ) : null}
    </PortraitFrame>
  );
});

const paint = (character: AvatarGalleryCharacter | null) => (character ? <Portrait character={character} /> : null);

/** Son grand portrait : la vignette d'abord (déjà là), l'image entière par-dessus dès qu'elle arrive. */
function Portrait({ character }: { character: AvatarGalleryCharacter }) {
  const motion = useTemperamentMotion(character.temperament, character.id, 0.4);
  return (
    <View style={[styles.portrait, { backgroundColor: character.tone }]}>
      <Animated.View style={[StyleSheet.absoluteFill, motion]}>
        <Image source={character.thumb} style={styles.image} resizeMode="cover" fadeDuration={0} />
        <Image source={character.portrait} style={styles.image} resizeMode="cover" fadeDuration={0} />
      </Animated.View>
      <SoftGradient width={PORTRAIT_WIDTH} height={SHADE} colors={["rgba(12, 6, 22, 0)", "rgba(12, 6, 22, 0.92)", "rgba(12, 6, 22, 0.92)"]} locations={[0, 0.7, 1]} style={styles.shade} />
    </View>
  );
}

const CAPTION = 680;
/** L'ombre du pied : elle monte de 180 points au-dessus du nom. */
const SHADE = 436;

const styles = StyleSheet.create({
  portrait: { flex: 1, overflow: "hidden" },
  image: { ...StyleSheet.absoluteFillObject, width: "100%", height: "100%" },
  shade: { top: STAGE_SIZE.height - SHADE },
  caption: { position: "absolute", left: 150, bottom: 60, width: CAPTION },
  story: { ...fonts.medium, fontSize: 28, lineHeight: 39.76, color: "#fff", marginTop: 12 },
});
