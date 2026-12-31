/**
 * SESSIONS EN DIRECT (administrateur) : qui regarde quoi, comment ça lui arrive, et la main pour mettre en pause, arrêter
 * ou écrire. Les salles d'abord vues comme des salles ; les comptes connectés sans rien lire ferment la page.
 */
import { Children, useCallback, useState, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { AdminGroupCard } from "@tentacle-tv/core/generated/AdminGroupCard";
import type { AdminIdleSession } from "@tentacle-tv/core/generated/AdminIdleSession";
import type { AdminSessionCard } from "@tentacle-tv/core/generated/AdminSessionCard";
import type { AdminSessionsPage } from "@tentacle-tv/core/generated/AdminSessionsPage";
import type { Said } from "@tentacle-tv/core/generated/Said";
import { Bone, Button, Caption, Face, Message, Panel, RoundButton, Row, Title, Txt, useContentWidth } from "@/kit";
import { faceSource } from "@/family/face/faceSource";
import { MePage } from "../parts/Page";
import { deliveryWords } from "./delivery";
import { HowItPlays } from "./HowItPlays";
import { MessageSheet } from "./MessageSheet";
import { RoomCard } from "./RoomCard";
import { StopSheet, type StopTarget } from "./StopSheet";
import { useLive, type Recipient } from "./useLive";
import { WatchingCard } from "./WatchingCard";

const NO_REASONS: readonly Said[] = [];
/** Deux colonnes au-delà. */
const TWO_FROM = 700;

export function SessionsScreen() {
  const { t } = useTranslation(["sessions", "settingsMobile"]);
  const live = useLive();
  const { page: data, refused, targets, limits, play, stopRoom, write } = live;
  const [details, setDetails] = useState<AdminSessionCard | null>(null);
  const [writing, setWriting] = useState<Recipient | null>(null);
  const [stopping, setStopping] = useState<StopTarget | null>(null);

  const askStop = useCallback((card: AdminSessionCard) => setStopping({ kind: "session", card }), []);
  const askStopRoom = useCallback((room: AdminGroupCard) => setStopping({ kind: "group", room }), []);
  const writeTo = useCallback((card: { id: string; userName: string }) => setWriting({ kind: "session", id: card.id, name: card.userName }), []);
  const toChat = data?.groupChat ?? false;
  const writeRoom = useCallback((room: AdminGroupCard) => setWriting({ kind: "group", id: room.groupId, toChat }), [toChat]);
  const stop = useCallback((target: StopTarget) => (target.kind === "session" ? play(target.card.id, "Stop") : stopRoom(target.room.groupId)), [play, stopRoom]);

  return (
    <MePage wide title={t("sessions:live")} lead={useLead(data)}>
      {data ? (
        <>
          <Load counts={data.counts} />
          {data.playing.length === 0 && data.groups.length === 0 ? <View style={st.nobody}><Title size="card">{t("sessions:empty")}</Title><Txt tone="ink2">{t("sessions:emptyHint")}</Txt></View> : null}
          <Columns>
            {data.playing.map((card) => (
              <WatchingCard key={card.id} card={card} live={targets.get(card.id)} onPlay={play} onStop={askStop} onWrite={writeTo} onDetails={setDetails} />
            ))}
          </Columns>
          {data.groups.length > 0 ? (
            <>
              <Caption>{t("sessions:sectionGroups")}</Caption>
              <Columns>{data.groups.map((room) => <RoomCard key={room.groupId} room={room} live={targets.get(room.groupId)} onWrite={writeRoom} onStop={askStopRoom} />)}</Columns>
            </>
          ) : null}
          {data.idle.length > 0 ? (
            <>
              <Caption>{t("sessions:sectionIdle")}</Caption>
              <Panel>{data.idle.map((one) => <Idle key={one.id} one={one} busy={targets.get(one.id)?.busy === "message"} onWrite={writeTo} />)}</Panel>
            </>
          ) : null}
        </>
      ) : refused ? (
        <Message title={t("sessions:loadError")} style={st.trouble}><Button icon="arrow_clockwise-bold" onPress={() => void live.again()}>{t("sessions:retry")}</Button></Message>
      ) : <Columns>{[0, 1].map((i) => <Bone key={i} height={210} radius={20} rank={i} style={st.bone} />)}</Columns>}
      <HowItPlays card={details} reasons={(details && targets.get(details.id)?.reasons) ?? NO_REASONS} onClose={() => setDetails(null)} />
      <MessageSheet to={writing} limits={limits} onClose={() => setWriting(null)} onSend={write} />
      <StopSheet target={stopping} onClose={() => setStopping(null)} onStop={stop} />
    </MePage>
  );
}

function useLead(data: AdminSessionsPage | undefined): string | undefined {
  const { t } = useTranslation(["sessions", "settingsMobile"]);
  if (!data) return undefined;
  return [
    data.playing.length > 0 ? t("sessions:playingCount", { count: data.playing.length }) : null,
    data.idle.length > 0 ? t("settingsMobile:me.liveIdle", { count: data.idle.length }) : null,
  ].filter(Boolean).join(", ") || undefined;
}

/** Ce que les lectures coûtent au serveur, dès qu'il en convertit une : sinon il n'y a rien à surveiller. */
function Load({ counts }: { counts: AdminSessionsPage["counts"] }) {
  const { t } = useTranslation("sessions");
  const some = counts.filter(([, count]) => count > 0);
  if (some.every(([kind]) => kind === "direct")) return null;
  return <Txt kind="note" tone="ink3" num style={st.load}>{some.map(([kind, count]) => t(deliveryWords(kind).count, { count })).join(", ")}</Txt>;
}

function Idle({ one, busy, onWrite }: { one: AdminIdleSession; busy: boolean; onWrite: (one: AdminIdleSession) => void }) {
  const { t } = useTranslation(["sessions", "family"]);
  const guest = one.familyGuestOf ? t("family:guestOf", { owner: one.familyGuestOf }) : null;
  const where = [one.app.name, one.app.device].filter(Boolean).join(", ");
  return (
    <Row
      title={one.userName} note={[guest, where, t("sessions:lastActive", { time: one.lastActive })].filter(Boolean).join("\n")}
      left={<Face name={one.userName} picture={one.face ? faceSource(one.face) : null} size={38} />}
      right={one.supportsRemoteControl ? <RoundButton icon="chat_text-regular" size={40} busy={busy} label={t("sessions:composerTitle", { name: one.userName })} onPress={() => onWrite(one)} /> : undefined}
    />
  );
}

/** Une colonne, ou deux en quinconce : les cartes n'ont pas la même hauteur. */
function Columns({ children }: { children: ReactNode }) {
  const two = useContentWidth() >= TWO_FROM;
  // `toArray` garde les clés : une lecture qui part n'en remonte pas une autre.
  const cards = Children.toArray(children);
  if (!two || cards.length < 2) return <View style={two ? st.half : null}>{cards}</View>;
  return (
    <View style={st.columns}>
      {[0, 1].map((side) => <View key={side} style={st.column}>{cards.filter((_, i) => i % 2 === side)}</View>)}
    </View>
  );
}

const st = StyleSheet.create({
  trouble: { marginTop: 24 },
  nobody: { gap: 6, marginBottom: 10 },
  load: { marginBottom: 14 },
  bone: { marginBottom: 24 },
  columns: { flexDirection: "row", alignItems: "flex-start", gap: 28 },
  column: { flex: 1 },
  half: { width: "50%", paddingRight: 14 },
});
