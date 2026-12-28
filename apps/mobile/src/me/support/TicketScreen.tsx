/** UN TICKET ET SON FIL : ce qu'on a dit, ce qu'on a répondu, et de quoi continuer. L'auteur peut le fermer en disant pourquoi ; l'administrateur change son état. */
import { useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreGesture, useCoreQuery, useWhenTexts } from "@tentacle-tv/api-client";
import { KeyboardAvoidingArea } from "@/components/ui/KeyboardAvoidingArea";
import { Bone, Button, Field, GiantTitle, Message, Panel, RoundButton, Txt } from "@/kit";
import { useAppSession } from "@/session/useAppSession";
import { haptic } from "@/utils/haptics";
import { ChoiceRow } from "../parts/ChoiceSheet";
import { MePage } from "../parts/Page";
import { useRefused } from "../parts/useRefused";
import { useHere } from "../useHere";
import { Bubble } from "./Bubble";
import { CloseTicketSheet } from "./CloseTicketSheet";
import { StatusTag } from "./StatusTag";
import { STATUSES, STATUS_WORD } from "./ticketWords";

export function TicketScreen({ id }: { id: string }) {
  const { t } = useTranslation(["tickets", "settingsMobile", "mueSettings"]);
  const { here } = useHere();
  const { userId } = useAppSession();
  const read = { domain: "community", type: "ticketDetail", id } as const;
  const view = useCoreQuery(read);
  const ticket = view.data?.ticket;
  const messages = ticket?.messages ?? [];
  const times = useWhenTexts([{ atMs: Date.parse(ticket?.createdAt ?? "") || 0, style: "long" as const }, ...messages.map((one) => ({ atMs: Date.parse(one.createdAt), style: "moment" as const }))]);
  const [reply, setReply] = useState("");
  const [closing, setClosing] = useState(false);
  const refused = useRefused();
  const send = useCoreGesture({ ask: (body: string) => ({ domain: "community", type: "ticketReply", id, body }), done: () => { haptic("success"); setReply(""); }, refused });
  const move = useCoreGesture({
    ask: (status: string) => ({ domain: "community", type: "ticketStatus", id, status }), refused,
    show: (status, cache) => cache.patch(read, (now) => ({ ...now, ticket: { ...now.ticket, status } })),
  });
  const closed = ticket?.status === "closed";
  return (
    <KeyboardAvoidingArea>
      <MePage title={ticket?.subject ?? ""} bare from={t("settingsMobile:me.tickets")}>
        {view.status === "refused" ? (
          <Message art="sad" title={t(view.code === "server_not_found" ? "ticketNotFound" : "loadFailed")}><Button kind="action" wide icon="arrow_clockwise-bold" onPress={() => void view.reload()}>{t("settingsMobile:me.again")}</Button></Message>
        ) : !ticket || !view.data ? <View style={st.waiting}><Bone width="80%" height={40} radius={10} /><Bone height={90} radius={20} /><Bone width="70%" height={70} radius={20} rank={1} /></View> : (
          <>
            <GiantTitle size="page" max={40} lines={3}>{ticket.subject}</GiantTitle>
            <View style={st.facts}>
              <StatusTag status={ticket.status} />
              <Txt kind="note" tone="ink3" style={st.fact}>{[t(view.data.categoryLabelKey as "categoryBug"), here?.admin ? t("by", { username: ticket.username }) : null, times[0]].filter(Boolean).join(", ")}</Txt>
            </View>
            {here?.admin ? (
              <Panel style={st.state}>
                <ChoiceRow title={t("changeStatus")} options={STATUSES.map((key) => ({ key, label: t(STATUS_WORD[key]) }))} value={ticket.status as (typeof STATUSES)[number]} onChange={(status) => void move.run(status)} />
              </Panel>
            ) : null}
            <View style={st.thread}>
              {messages.map((one, i) => <Bubble key={one.id} message={one} mine={one.jellyfinUserId === userId} when={times[i + 1] ?? ""} />)}
            </View>
            {closed ? <Txt tone="ink3">{t("ticketClosed")}</Txt> : (
              <>
                <View style={st.reply}>
                  <View style={st.grow}><Field label={t("settingsMobile:me.reply")} value={reply} onChange={setReply} placeholder={t("replyPlaceholder")} maxLength={5000} multiline /></View>
                  <RoundButton icon="paper_plane_right-fill" kind="action" label={t("mueSettings:support.send")} busy={send.pending} disabled={!reply.trim()} onPress={() => void send.run(reply.trim())} />
                </View>
                {here && !here.admin ? <Button wide onPress={() => setClosing(true)} style={st.close}>{t("closeTicket")}</Button> : null}
              </>
            )}
          </>
        )}
        <CloseTicketSheet id={id} visible={closing} onClose={() => setClosing(false)} />
      </MePage>
    </KeyboardAvoidingArea>
  );
}

const st = StyleSheet.create({
  waiting: { gap: 18 },
  facts: { flexDirection: "row", alignItems: "center", flexWrap: "wrap", gap: 10, marginTop: 14 },
  fact: { flexShrink: 1 },
  state: { marginTop: 16 },
  thread: { marginTop: 24, marginBottom: 20, gap: 12 },
  reply: { flexDirection: "row", alignItems: "flex-end", gap: 10 },
  grow: { flex: 1 },
  close: { marginTop: 22 },
});
