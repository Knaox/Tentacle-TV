import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeInRight, FadeOutRight } from "react-native-reanimated";
import type { IconName } from "../../icons/Icon";
import { colors } from "../../theme/tokens";
import { NOTE, NoteCard } from "./NoteCard";

/**
 * Un avis bref, en haut à droite, qui ne prend JAMAIS le focus : ce qu'un
 * geste vient de faire (« Demande envoyée »), ou pourquoi il ne fait rien
 * (« Ce titre n'est pas disponible dans votre bibliothèque. »). Il s'efface
 * seul : c'est l'intégration qui le retire à l'heure (`durationMs`).
 *
 * Un seul à la fois : le suivant remplace le précédent. Posé par son coin, à
 * sa taille — jamais une vue plein écran par-dessus les focalisables.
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

const GLYPH: Record<NoticeKind, { name: IconName; color: string }> = {
  info: { name: "info", color: colors.text },
  success: { name: "check", color: colors.accent },
  error: { name: "alert", color: colors.warningFg },
};

export const NoticeToast = memo(function NoticeToast({ notice, top = NOTE.top }: { notice: NoticeModel | null; top?: number }) {
  if (!notice) return null;
  const glyph = GLYPH[notice.kind];
  return (
    <View pointerEvents="none" style={[styles.layer, { top }]}>
      <Animated.View key={notice.id} entering={FadeInRight.duration(360)} exiting={FadeOutRight.duration(240)}>
        <NoteCard icon={glyph.name} iconColor={glyph.color} title={notice.title} text={notice.text} textLines={4} />
      </Animated.View>
    </View>
  );
});

const styles = StyleSheet.create({
  layer: { position: "absolute", right: NOTE.right, width: NOTE.width },
});
