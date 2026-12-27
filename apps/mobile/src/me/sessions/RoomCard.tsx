import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { buttonStatus, type Feedback } from "@tentacle-tv/shared";
import type { AdminGroupCard } from "@tentacle-tv/core/generated/AdminGroupCard";
import type { AdminGroupMember } from "@tentacle-tv/core/generated/AdminGroupMember";
import { Button, Face, Panel, Row, Tag, Txt } from "@/kit";
import { faceSource } from "@/family/face/faceSource";
import { CommandLine } from "./CommandLine";
import { deliveryWords } from "./delivery";
import { Stage } from "./Stage";

interface RoomCardProps {
  room: AdminGroupCard;
  offset: number;
  feedback: Feedback | undefined;
  onWrite: (room: AdminGroupCard) => void;
  onStop: (room: AdminGroupCard) => void;
}

/** Une salle : ce qu'on y regarde, qui y est et s'il suit, puis un mot à tous ou l'arrêt pour tous. */
export const RoomCard = memo(function RoomCard({ room, offset, feedback, onWrite, onStop }: RoomCardProps) {
  const { t } = useTranslation("sessions");
  const place = { positionTicks: room.positionTicks, positionAt: room.positionAt, runTimeTicks: room.runTimeTicks, isPaused: room.isPaused, offset };
  return (
    <View style={st.card}>
      {room.title ? <Stage scene={room.scene} poster={room.artwork} name={room.title.title} paused={t("paused")} {...place} /> : null}
      <View style={st.head}>
        <Txt kind="row">{room.title?.full ?? t("groupOf", { count: room.members.length })}</Txt>
        {room.title ? <Txt kind="note" tone="ink3">{t("groupOf", { count: room.members.length })}</Txt> : null}
      </View>
      <Panel>{room.members.map((one) => <Member key={one.userId} member={one} />)}</Panel>
      <CommandLine feedback={feedback} />
      <View style={st.actions}>
        <Button size="small" icon="chat_text-regular" busy={buttonStatus(feedback, ["message"]) === "busy"} onPress={() => onWrite(room)} style={st.action}>{t("messageGroup")}</Button>
        <Button size="small" icon="stop-regular" busy={buttonStatus(feedback, ["Stop"]) === "busy"} onPress={() => onStop(room)} style={st.action}>{t("stopAll")}</Button>
      </View>
    </View>
  );
});

function Member({ member }: { member: AdminGroupMember }) {
  const { t } = useTranslation("sessions");
  const { status, driftMs, app } = member;
  const state = status === "drift" ? t("drift", { ms: driftMs ?? 0 }) : status === "buffering" ? t("buffering") : status === "notInPlayback" ? t("notInPlayback") : t("inSync");
  const device = app ? [app.name, app.device].filter(Boolean).join(", ") : null;
  const how = [member.delivery ? t(deliveryWords(member.delivery).label) : null, member.noSession ? t("noSession") : null, state].filter(Boolean).join(", ");
  return (
    <Row
      title={member.userName} note={[device, how].filter(Boolean).join("\n")}
      left={<Face name={member.userName} picture={member.face ? faceSource(member.face) : null} size={38} />}
      right={member.isHost ? <Tag>{t("host")}</Tag> : undefined}
    />
  );
}

const st = StyleSheet.create({
  card: { marginBottom: 30 },
  head: { marginTop: 12, marginBottom: 10, gap: 1 },
  actions: { flexDirection: "row", flexWrap: "wrap", gap: 8, marginTop: 12 },
  action: { flexGrow: 1 },
});
