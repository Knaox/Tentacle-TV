import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeInRight } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { colors } from "../../theme/tokens";
import { NOTE, NoteCard } from "./NoteCard";

/**
 * « Jumelage expiré » : la sauvegarde de la progression est en pause (le
 * jeton Jellyfin de l'appareil est mort côté serveur). Un avis en haut à
 * droite, NON focalisable — il informe sans voler le focus — qui disparaît de
 * lui-même dès qu'un jeton frais revient.
 *
 * Contrat : monté par l'app quand `useStreamingConfig(token).data?.tokenExpired`.
 * `EXPIRED_BANNER_BOTTOM` dit où il s'arrête : ce qui s'affiche au même
 * endroit (les messages de l'administrateur) se pose dessous.
 */

const TEXT_LINES = 3;

export const ExpiredPairingBanner = memo(function ExpiredPairingBanner() {
  const { t } = useTranslation("pairing");
  return (
    <View pointerEvents="none" style={styles.layer}>
      <Animated.View entering={FadeInRight.duration(360)}>
        <NoteCard icon="alert" iconColor={colors.warningFg} title={t("tvPairingExpiredTitle")} text={t("tvPairingExpiredText")} titleLines={1} textLines={TEXT_LINES} />
      </Animated.View>
    </View>
  );
});

/** Le bas de l'avis, sa phrase sur trois lignes. */
export const EXPIRED_BANNER_BOTTOM = NOTE.top + NOTE.padY * 2 + NOTE.titleLine + NOTE.textLine * TEXT_LINES;

const styles = StyleSheet.create({
  layer: { position: "absolute", top: NOTE.top, right: NOTE.right },
});
