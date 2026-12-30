import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeInRight, FadeOutRight, LinearTransition } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { MOTION_ENABLED } from "../../motion/motion";
import { NOTE, NoteCard } from "./NoteCard";

/**
 * Ce qui informe sans jamais prendre le focus, en haut à droite, film compris :
 * les messages que l'administrateur envoie à ce téléviseur (deux au plus), puis,
 * dessous, « Jumelage expiré » — la sauvegarde de la progression est en pause, le
 * jeton Jellyfin de l'appareil est mort côté serveur. Rien ne se ferme d'un
 * geste : un message s'efface seul, l'avis du jumelage dès qu'un jeton frais
 * revient.
 *
 * Contrat : `useSessionMessages` alimente la liste (il borne le délai à 3–60 s,
 * 15 s par défaut, et retire le message à échéance) ; `pairingExpired` vient de
 * `usePairingExpired`.
 */
export interface SessionMessageModel {
  id: string | number;
  header?: string;
  text?: string;
}

const MOVE = MOTION_ENABLED ? { entering: FadeInRight.duration(360), exiting: FadeOutRight.duration(240), layout: LinearTransition.duration(240) } : {};

export const NoteStack = memo(function NoteStack({ messages, pairingExpired }: { messages: readonly SessionMessageModel[]; pairingExpired: boolean }) {
  const { t } = useTranslation(["sessions", "pairing"]);
  if (messages.length === 0 && !pairingExpired) return null;
  return (
    <View pointerEvents="none" style={styles.stack}>
      {messages.slice(-2).map((message) => (
        <Animated.View key={message.id} {...MOVE}>
          {/* Sans titre à lui, le message dit de qui il vient. */}
          <NoteCard icon="message" title={message.header || t("sessions:messageFrom")} text={message.text} titleLines={2} />
        </Animated.View>
      ))}
      {pairingExpired ? (
        <Animated.View key="expired" {...MOVE}>
          <NoteCard icon="alert" title={t("pairing:tvPairingExpiredTitle")} text={t("pairing:tvPairingExpiredText")} titleLines={1} />
        </Animated.View>
      ) : null}
    </View>
  );
});

const styles = StyleSheet.create({
  stack: { position: "absolute", top: NOTE.top, right: NOTE.right, gap: NOTE.gap },
});
