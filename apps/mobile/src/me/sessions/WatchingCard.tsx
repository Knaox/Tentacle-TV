import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { AdminSessionCard } from "@tentacle-tv/core/generated/AdminSessionCard";
import type { LiveTarget } from "@tentacle-tv/core/generated/LiveTarget";
import { Button, Face, Icon, Picture, Press, Txt } from "@/kit";
import { faceSource } from "@/family/face/faceSource";
import { useSay } from "@/utils/said";
import { CommandLine } from "./CommandLine";
import { deliveryWords } from "./delivery";
import { Listening, Stage } from "./Stage";
import type { Playstate } from "./useLive";

interface WatchingCardProps {
  card: AdminSessionCard;
  /** Où elle en est, pourquoi le serveur convertit, et la commande en route. */
  live: LiveTarget | undefined;
  onPlay: (id: string, command: Playstate) => void;
  onStop: (card: AdminSessionCard) => void;
  onWrite: (card: AdminSessionCard) => void;
  onDetails: (card: AdminSessionCard) => void;
}

/**
 * Une lecture : l'image et où elle en est, qui regarde quoi et sur quel appareil, puis la main dessus. Si le serveur doit
 * convertir, la première raison se lit ici ; le reste est derrière l'appui.
 */
export const WatchingCard = memo(function WatchingCard({ card, live, onPlay, onStop, onWrite, onDetails }: WatchingCardProps) {
  const { t } = useTranslation(["sessions", "settingsMobile", "family"]);
  const { title, listening, isPaused, userName } = card;
  const words = deliveryWords(card.delivery);
  const { say } = useSay();
  const place = live?.place;
  const why = live?.reasons[0];
  const headline = t(listening ? "settingsMobile:me.listens" : "settingsMobile:me.watches", { name: userName, title: title.title });
  const heavy = card.delivery === "audio" || card.delivery === "video";
  const lines = [title.episode, card.subline, card.familyGuestOf ? t("family:guestOf", { owner: card.familyGuestOf }) : null].filter(Boolean);
  const arrives = [card.appText, t(`sessions:${words.label}`)].filter(Boolean).join(", ");
  return (
    <View style={st.card}>
      {listening || !place ? null : <Stage scene={card.scene} poster={card.artwork} name={title.title} paused={t("sessions:paused")} place={place} />}
      <Press scale={0.985} label={[headline, ...lines, arrives].join(". ")} hint={t("settingsMobile:me.liveDetails")} onPress={() => onDetails(card)} style={st.who}>
        {listening ? <Picture source={card.artwork} shape="square" radius={10} icon="music_notes-regular" style={st.cover} /> : <Face name={userName} picture={card.face ? faceSource(card.face) : null} size={40} />}
        <View style={st.grow}>
          <Txt kind="row" lines={3}>{headline}</Txt>
          {lines.length > 0 ? <Txt kind="note" tone="ink2">{lines.join("\n")}</Txt> : null}
          <Txt kind="note" tone="ink3">{arrives}</Txt>
          {heavy && why ? <Txt kind="note" tone="warn">{say(why)}</Txt> : null}
        </View>
        <Icon name="caret_right-bold" size={14} tone="ink3" />
      </Press>
      {listening && place ? <Listening place={place} /> : null}
      <CommandLine line={live?.line} />
      {card.supportsRemoteControl ? (
        <View style={st.actions}>
          <Button size="small" icon={isPaused ? "play-fill" : "pause-fill"} busy={live?.busy === "playstate"} onPress={() => onPlay(card.id, isPaused ? "Unpause" : "Pause")} style={st.action}>{t(isPaused ? "sessions:resume" : "sessions:pause")}</Button>
          {card.offersMessage ? <Button size="small" icon="chat_text-regular" busy={live?.busy === "message"} onPress={() => onWrite(card)} style={st.action}>{t("sessions:message")}</Button> : null}
          <Button size="small" icon="stop-regular" busy={live?.busy === "stop"} onPress={() => onStop(card)} style={st.action}>{t("sessions:stop")}</Button>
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
