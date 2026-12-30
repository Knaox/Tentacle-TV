import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { FadeIn, FadeOut } from "react-native-reanimated";
import { MOTION_ENABLED } from "../../motion/motion";
import { FOCUS_INK, FOCUS_INK_SOFT, FOCUS_WHITE } from "../../skin/skin";
import { fonts } from "../../theme/tokens";

/**
 * Un avis BREF, en pilule blanche au pied de l'écran, qui ne prend jamais le
 * focus : ce qu'un geste vient de faire (« Demande envoyée »), pourquoi il ne
 * fait rien, ou ce que fera le suivant (« Appuyez de nouveau sur OK… »). Il
 * s'efface seul : c'est l'intégration qui le retire à l'heure. Un seul à la
 * fois : le suivant remplace le précédent.
 *
 * Il n'est pas plus large que ses mots : tvOS ne propose plus au focus ce qu'une
 * vue recouvre, même vide, même `pointerEvents="none"`. Une bande d'un bord à
 * l'autre éteignait ce qui passe au pied de la page.
 */

export type NoticeKind = "info" | "success" | "error";

export interface NoticeModel {
  id: number;
  kind: NoticeKind;
  title: string;
  /** La phrase qui suit le titre (« Pour suivre son état, … »). */
  text?: string;
  /** Le temps d'affichage, tenu par l'intégration. */
  durationMs?: number;
}

export const NoticeToast = memo(function NoticeToast({ notice }: { notice: Pick<NoticeModel, "id" | "title" | "text"> | null }) {
  if (!notice) return null;
  return (
    <View pointerEvents="none" style={styles.layer}>
      <Animated.View
        key={notice.id}
        entering={MOTION_ENABLED ? FadeIn.duration(180) : undefined}
        exiting={MOTION_ENABLED ? FadeOut.duration(160) : undefined}
        style={styles.pill}
        accessibilityRole="alert"
      >
        <Text style={styles.title} numberOfLines={2}>
          {notice.title}
          {notice.text ? <Text style={styles.text}>{`  ${notice.text}`}</Text> : null}
        </Text>
      </Animated.View>
    </View>
  );
});

const styles = StyleSheet.create({
  layer: { position: "absolute", bottom: 70, alignSelf: "center", zIndex: 20 },
  pill: { maxWidth: 1400, paddingVertical: 20, paddingHorizontal: 36, borderRadius: 40, borderCurve: "circular", backgroundColor: FOCUS_WHITE },
  title: { ...fonts.bold, fontSize: 28, lineHeight: 33.6, color: FOCUS_INK, textAlign: "center" },
  text: { ...fonts.medium, color: FOCUS_INK_SOFT },
});
