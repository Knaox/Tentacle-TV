import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { buttonStatus, type Feedback } from "@tentacle-tv/shared";
import type { AdminSessionCard } from "@tentacle-tv/core/generated/AdminSessionCard";
import { Button, Face, Icon, Picture, Press, Txt } from "@/kit";
import { faceSource } from "@/family/face/faceSource";
import { CommandLine } from "./CommandLine";
import { deliveryWords } from "./delivery";
import { useReasons } from "./HowItPlays";
import { Listening, Stage } from "./Stage";
import type { Playstate } from "./useLive";

interface WatchingCardProps {
  card: AdminSessionCard;
  offset: number;
  feedback: Feedback | undefined;
  onPlay: (id: string, command: Playstate) => void;
  onStop: (card: AdminSessionCard) => void;
  onWrite: (card: AdminSessionCard) => void;
  onDetails: (card: AdminSessionCard) => void;
}

/**
 * Une lecture : l'image et où elle en est, qui regarde quoi et sur quel appareil, puis la main dessus. Si le serveur doit
 * convertir, la première raison se lit ici ; le reste est derrière l'appui.
 */
export const WatchingCard = memo(function WatchingCard({ card, offset, feedback, onPlay, onStop, onWrite, onDetails }: WatchingCardProps) {
  const { t } = useTranslation(["sessions", "settingsMobile", "family"]);
  const { title, listening, isPaused, userName } = card;
  const words = deliveryWords(card.delivery);
  const reasons = useReasons(card.explanation);
  const place = { positionTicks: card.positionTicks, positionAt: card.positionAt, runTimeTicks: card.runTimeTicks, isPaused, offset };
  const headline = t(listening ? "settingsMobile:me.listens" : "settingsMobile:me.watches", { name: userName, title: title.title });
  const heavy = card.delivery === "audio" || card.delivery === "video";
  const lines = [title.episode, card.subline, card.familyGuestOf ? t("family:guestOf", { owner: card.familyGuestOf }) : null].filter(Boolean);
  const arrives = [card.appText, t(`sessions:${words.label}`)].filter(Boolean).join(", ");
  return (
    <View style={st.card}>
      {listening ? null : <Stage scene={card.scene} poster={card.artwork} name={title.title} paused={t("sessions:paused")} {...place} />}
      <Press scale={0.985} label={[headline, ...lines, arrives].join(". ")} hint={t("settingsMobile:me.liveDetails")} onPress={() => onDetails(card)} style={st.who}>
        {listening ? <Picture source={card.artwork} shape="square" radius={10} icon="music_notes-regular" style={st.cover} /> : <Face name={userName} picture={card.face ? faceSource(card.face) : null} size={40} />}
        <View style={st.grow}>
          <Txt kind="row" lines={3}>{headline}</Txt>
          {lines.length > 0 ? <Txt kind="note" tone="ink2">{lines.join("\n")}</Txt> : null}
          <Txt kind="note" tone="ink3">{arrives}</Txt>
          {heavy && reasons[0] ? <Txt kind="note" tone="warn">{reasons[0]}</Txt> : null}
        </View>
        <Icon name="caret_right-bold" size={14} tone="ink3" />
      </Press>
      {listening ? <Listening {...place} /> : null}
      <CommandLine feedback={feedback} />
      {card.supportsRemoteControl ? (
        <View style={st.actions}>
          <Button size="small" icon={isPaused ? "play-fill" : "pause-fill"} busy={buttonStatus(feedback, ["Pause", "Unpause"]) === "busy"} onPress={() => onPlay(card.id, isPaused ? "Unpause" : "Pause")} style={st.action}>{t(isPaused ? "sessions:resume" : "sessions:pause")}</Button>
          {card.offersMessage ? <Button size="small" icon="chat_text-regular" busy={buttonStatus(feedback, ["message"]) === "busy"} onPress={() => onWrite(card)} style={st.action}>{t("sessions:message")}</Button> : null}
          <Button size="small" icon="stop-regular" busy={buttonStatus(feedback, ["Stop"]) === "busy"} onPress={() => onStop(card)} style={st.action}>{t("sessions:stop")}</Button>
        </View>
      ) : <Txt kind="note" tone="ink3" style={st.locked}>{t("sessions:noRemote")}</Txt>}
    </View>
  );
});

const st = StyleSheet.create({
  card: { marginBottom: 30 },
  who: { flexDirection: "row", alignItems: "center", gap: 12, marginTop: 12 },
  cover: { width: 64 },
  grow: { flex: 1, gap: 1 },
  actions: { flexDirection: "row", flexWrap: "wrap", gap: 8, marginTop: 12 },
  action: { flexGrow: 1 },
  locked: { marginTop: 10 },
});
