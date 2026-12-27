/** UN SOUCI ? Écrire à l'administrateur, et suivre ce qu'il en dit. L'administrateur, lui, voit ceux de tout le monde, avec leur auteur. */
import { useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCorePages, useWhenTexts } from "@tentacle-tv/api-client";
import { Bone, Button, Chips, EmptyLine, Message, Panel, Row } from "@/kit";
import { MePage } from "../parts/Page";
import { useHere } from "../useHere";
import { NewTicketSheet } from "./NewTicketSheet";
import { StatusTag } from "./StatusTag";
import { FILTER_WORD, STATUSES, type TicketStatus } from "./ticketWords";

const LIMIT = 20;

export function TicketsScreen() {
  const { t } = useTranslation(["tickets", "mueSettings", "settingsMobile"]);
  const router = useRouter();
  const { here } = useHere();
  const all = here?.admin === true;
  const [filter, setFilter] = useState<"all" | TicketStatus>("all");
  const [writing, setWriting] = useState(false);
  const list = useCorePages(
    (page: number) => (here ? { domain: "community", type: "ticketsList", all, page, limit: LIMIT, ...(filter === "all" ? {} : { status: filter }) } as const : null),
    { first: 1, next: (page) => (page.page < page.totalPages ? page.page + 1 : null) },
  );
  const tickets = list.pages.flatMap((page) => page.results);
  const when = useWhenTexts(tickets.map((ticket) => ({ atMs: Date.parse(ticket.updatedAt), style: "moment" as const })));
  const open = useCallback((id: string) => router.push({ pathname: "/support", params: { ticketId: id } }), [router]);
  return (
    <MePage title={t("mueSettings:support.title")} lead={all ? t("settingsMobile:me.ticketsAdmin") : t("mueSettings:support.lead")} from={t("settingsMobile:sections.help")}>
      <Button kind="action" size="big" wide icon="plus-bold" onPress={() => setWriting(true)} style={st.write}>{t("newTicket")}</Button>
      <Chips label={t("myTickets")} value={filter} onChange={setFilter} options={(["all", ...STATUSES] as const).map((key) => ({ key, label: t(FILTER_WORD[key]) }))} />
      <View style={st.list}>
        {list.status === "refused" ? (
          <Message art="sad" title={t("loadFailed")}><Button kind="action" wide icon="arrow_clockwise-bold" onPress={() => void list.reload()}>{t("settingsMobile:me.again")}</Button></Message>
        ) : list.status === "loading" ? <Panel loose style={st.waiting}>{[0, 1, 2].map((i) => <Bone key={i} height={38} rank={i} />)}</Panel> : tickets.length === 0 ? (
          <EmptyLine title={t(filter === "all" ? "mueSettings:support.empty" : "mueSettings:support.noMatch")} />
        ) : (
          <Panel>
            {tickets.map((ticket, i) => (
              <Row key={ticket.id} title={ticket.subject} note={[all ? t("by", { username: ticket.username }) : null, when[i]].filter(Boolean).join(", ")} right={<StatusTag status={ticket.status} />} onPress={() => open(ticket.id)} />
            ))}
          </Panel>
        )}
        {list.hasMore ? <Button wide busy={list.loadingMore} onPress={() => list.more()} style={st.more}>{t("settingsMobile:me.older")}</Button> : null}
      </View>
      <NewTicketSheet visible={writing} onClose={() => setWriting(false)} onSent={open} />
    </MePage>
  );
}

const st = StyleSheet.create({ write: { marginBottom: 18 }, list: { marginTop: 16 }, waiting: { gap: 18 }, more: { marginTop: 14 } });
