import { memo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreFeature } from "@tentacle-tv/api-client";
import type { WtSessionView } from "@tentacle-tv/core/generated/WtSessionView";
import { Bone, Button, GiantTitle, RoundButton, Txt, useKitSize } from "@/kit";
import { toast } from "@/kit/shell";
import { aimPlayer } from "@/player/openPlayer";
import { ChatSheet } from "../chat/ChatSheet";
import { InviteCard } from "../invite/InviteCard";
import { doInRoom } from "../session/roomDoor";
import { launchForAll } from "../session/roomGate";
import { openAffinityPage } from "../session/roomPaths";
import { useRoomChat } from "../session/roomStore";
import { LeaveSheet } from "./LeaveSheet";
import type { HallProgram } from "./useHallProgram";

interface Props {
  session: WtSessionView;
  program: HallProgram | null | undefined;
  /** La conversation est déjà à l'écran. */
  chatBeside: boolean;
  /** La largeur de cette colonne, quand elle ne prend pas toute la page. */
  width?: number;
}

/** Sous la salle : le titre au programme, le lancer pour tous, puis trouver quoi regarder, parler, partir. */
export const HallAbout = memo(function HallAbout({ session, program, chatBeside, width }: Props) {
  const { t } = useTranslation("watchTogether");
  const { pad } = useKitSize();
  const router = useRouter();
  const [busy, setBusy] = useState(false);
  const [talking, setTalking] = useState(false);
  const [leaving, setLeaving] = useState(false);
  const hasAffinity = useCoreFeature("watchTogether.affinity");
  const hasChat = useCoreFeature("watchTogether.chat");
  const unread = useRoomChat()?.unread ?? 0;

  const alone = (session.room?.members.length ?? 0) < 2;
  // En direct, Jellyfin ne dit pas si quelqu'un regarde : ouvrir le titre le relance pour tous, là où le groupe en est.
  const playing = session.live && session.transport !== "syncplay";
  const start = async () => {
    setBusy(true);
    await (playing ? doInRoom({ type: "sessionJoinPlayback" }) : launchForAll());
    setBusy(false);
  };
  const find = () => (alone ? toast({ text: t("affinityNeedTwo"), icon: "users_three-regular" }) : openAffinityPage());
  const words = program
    ? t(playing ? (alone && session.mayInvite ? "roomAlone" : "roomHint") : alone && session.mayInvite ? "hallWaitingAlone" : "hallWaiting")
    : t(session.waitingHidden ? "hallWaitingHidden" : alone ? "hallAskAlone" : "hallAskTogether");
  return (
    <View>
      {session.invites.map((invite) => <InviteCard key={invite.inviteId} invite={invite} />)}
      <Txt kind="note" tone="ink3">{program === null ? " " : t("onTheProgram")}</Txt>
      {program === undefined ? <Bone width="80%" height={54} radius={14} /> : <GiantTitle size="page" lines={2} max={pad ? 78 : 60} width={width}>{program?.title ?? t("hallAsk")}</GiantTitle>}
      {program?.line ? <Txt kind="metaStrong" tone="ink2" num style={st.line}>{program.line}</Txt> : null}
      <Txt tone="ink2" style={st.words}>{words}</Txt>
      {/* Sur une tablette, les gestes tiennent sur une ligne. */}
      <View style={pad ? st.gestures : null}>
        {program === null ? (
          <Button kind="action" size="big" wide={!pad} icon="magnifying_glass-regular" onPress={() => router.push("/search")}>{t("hallChoose")}</Button>
        ) : (
          <Button
            kind="action" size="big" wide={!pad} icon="play-fill" busy={busy} disabled={program === undefined} onPress={() => void start()}
            onPressIn={() => { if (program) aimPlayer(program.id); }} testID="wt-hall-start"
          >
            {t(playing ? "hallRejoin" : alone ? "startPlayback" : "hallStart")}
          </Button>
        )}
        <View style={pad ? st.rowPad : st.row}>
          {hasAffinity ? <Button size={pad ? "big" : undefined} onPress={find} style={pad ? null : st.grow} testID="wt-affinity">{t("affinityFind")}</Button> : null}
          {hasChat && !chatBeside ? <RoundButton icon="chat_circle_text-regular" label={unread > 0 ? t("chatUnreadAria", { count: unread }) : t("chatOpenAria")} dot={unread > 0} onPress={() => setTalking(true)} testID="wt-hall-chat" /> : null}
          {hasAffinity || hasChat ? <RoundButton icon="sign_out-regular" label={t("leaveGroup")} onPress={() => setLeaving(true)} testID="wt-leave" />
            : <Button icon="sign_out-regular" onPress={() => setLeaving(true)} style={pad ? null : st.grow} testID="wt-leave">{t("leaveGroup")}</Button>}
        </View>
      </View>
      {hasChat ? null : <Txt kind="note" tone="ink3" style={st.direct}>{t("direct.noChatHint")}</Txt>}
      <LeaveSheet visible={leaving} onClose={() => setLeaving(false)} />
      {hasChat && !chatBeside ? <ChatSheet visible={talking} onClose={() => setTalking(false)} /> : null}
    </View>
  );
});

const st = StyleSheet.create({
  line: { marginTop: 8 },
  words: { marginTop: 8, marginBottom: 14, maxWidth: 520 },
  gestures: { flexDirection: "row", flexWrap: "wrap", alignItems: "center", gap: 10 },
  row: { flexDirection: "row", gap: 10, marginTop: 10 },
  // Chacun se range à la suite de « Lancer », et passe à la ligne seul.
  rowPad: { display: "contents" },
  grow: { flex: 1 },
  direct: { marginTop: 18 },
});
