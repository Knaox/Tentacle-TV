import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { STAGE_SIZE } from "../../background/SoftGradient";
import { Presented } from "../../motion/Presented";
import { colors, fonts } from "../../theme/tokens";
import { PlayerNotice } from "./PlayerNotice";
import { RingSpinner } from "./RingSpinner";
import { FLOATING, PLAYER } from "./surfaces";

/**
 * Ce que le lecteur dit sans rien demander — aucun de ces éléments n'est
 * focalisable :
 * - `BufferingBadge` : la mémoire tampon se remplit (rechargement doux compris) ;
 *   dessous, en fondu, une ligne discrète quand l'attente a une raison à dire
 *   (« Le transcodage peut prendre un peu plus de temps ») ;
 * - `QualityNotice` : le plafond automatique de débit a réduit la qualité ;
 * - `ErrorBanner` : une erreur de lecture, qui s'efface seule (8 s, côté app).
 */

const BADGE = 128;

function BufferingHint({ text, appear }: { text: string; appear: SharedValue<number> }) {
  const fade = useAnimatedStyle(() => ({ opacity: appear.value }));
  return (
    <Animated.View style={[styles.hintAnchor, fade]}>
      <View style={styles.hint}>
        <Text style={styles.hintText} numberOfLines={1}>{text}</Text>
      </View>
    </Animated.View>
  );
}

/** L'indicateur reste au centre exact de l'image ; la ligne se pose dessous, hors de sa mise en page. */
export const BufferingBadge = memo(function BufferingBadge({ hint }: { hint?: string | null }) {
  return (
    <View pointerEvents="none" style={styles.center}>
      <View>
        <View style={styles.badge}>
          <RingSpinner />
        </View>
        <Presented value={hint ?? null} motion="reveal">{(text, appear) => <BufferingHint text={text} appear={appear} />}</Presented>
      </View>
    </View>
  );
});

export const QualityNotice = memo(function QualityNotice({ text }: { text: string }) {
  return <PlayerNotice icon="gauge" title={text} />;
});

export const ErrorBanner = memo(function ErrorBanner({ title, message }: { title: string; message?: string }) {
  return <PlayerNotice icon="alert" tint={colors.errorFg} title={title} detail={message} />;
});

const styles = StyleSheet.create({
  // Au centre de l'écran, à sa seule taille : plein écran, il recouvrait les commandes, et tvOS ne les atteignait plus
  // tant que la lecture attendait le réseau.
  center: { position: "absolute", top: (STAGE_SIZE.height - BADGE) / 2, alignSelf: "center" },
  badge: { width: BADGE, height: BADGE, borderRadius: BADGE / 2, alignItems: "center", justifyContent: "center", backgroundColor: FLOATING },
  // Plus large que l'indicateur : centrée sous lui, sur toute la largeur utile.
  hintAnchor: { position: "absolute", top: BADGE + 26, left: -600, right: -600, alignItems: "center" },
  hint: { height: 60, borderRadius: 30, paddingHorizontal: 30, justifyContent: "center", backgroundColor: FLOATING },
  hintText: { ...fonts.text[500], fontSize: 26, color: PLAYER.ink },
});
