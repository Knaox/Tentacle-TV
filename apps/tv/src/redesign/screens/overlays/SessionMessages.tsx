import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeInRight, FadeOutRight } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { NOTE, NoteCard } from "./NoteCard";

/**
 * Les messages que l'administrateur envoie à ce téléviseur (tableau de bord
 * de Jellyfin ou de Tentacle) — deux au plus, en haut à droite, par-dessus
 * tout, film compris. Rien ne se ferme d'un geste : un bandeau focalisable
 * volerait le focus. Chacun s'efface seul.
 *
 * Contrat : `onSessionMessage` alimente la liste (l'hôte borne le délai à
 * 3–60 s, 15 s par défaut, et retire le message à échéance). `top` : le haut
 * de la pile — sa place d'office, ou sous l'avis du jumelage expiré quand il
 * est affiché (`EXPIRED_BANNER_BOTTOM`).
 */

export interface SessionMessageModel {
  id: string | number;
  header?: string;
  text?: string;
  /** 0 → 1 : ce qui reste du délai d'affichage, et le délai : tenus par l'intégration. */
  remaining: number;
  durationMs?: number;
}

export const SessionMessages = memo(function SessionMessages({ messages, top = NOTE.top }: {
  messages: SessionMessageModel[];
  top?: number;
}) {
  const { t } = useTranslation("sessions");
  if (!messages.length) return null;
  return (
    <View pointerEvents="none" style={[styles.layer, { top }]}>
      {messages.slice(-2).map((message) => (
        <Animated.View key={message.id} entering={FadeInRight.duration(360)} exiting={FadeOutRight.duration(300)}>
          {/* Sans titre à lui, le message dit de qui il vient. */}
          <NoteCard icon="message" title={message.header || t("messageFrom")} text={message.text} titleLines={2} />
        </Animated.View>
      ))}
    </View>
  );
});

const styles = StyleSheet.create({
  layer: { position: "absolute", right: NOTE.right, width: NOTE.width, gap: NOTE.gap },
});
