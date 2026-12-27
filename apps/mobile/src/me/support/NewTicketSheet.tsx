import { useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreGesture } from "@tentacle-tv/api-client";
import { Button, Chips, Field, Title } from "@/kit";
import { Sheet, SheetScroll, toast } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import { useRefused } from "../parts/useRefused";
import { CATEGORIES, type Category } from "./ticketWords";

/** Un nouveau ticket : de quoi il s'agit, puis ce qui se passe. Refermée sans envoyer, la feuille garde ce qui était écrit. */
export function NewTicketSheet({ visible, onClose, onSent }: { visible: boolean; onClose: () => void; onSent: (id: string) => void }) {
  const { t } = useTranslation(["tickets", "mueSettings"]);
  const [subject, setSubject] = useState("");
  const [category, setCategory] = useState<Category>("general");
  const [body, setBody] = useState("");
  const { run, pending } = useCoreGesture({
    ask: () => ({ domain: "community", type: "ticketCreate", subject: subject.trim(), body: body.trim(), category }),
    done: (ticket) => {
      haptic("success");
      onClose();
      setSubject("");
      setBody("");
      toast({ text: t("mueSettings:support.sent") });
      onSent(ticket.id);
    },
    refused: useRefused(),
  });
  return (
    <Sheet visible={visible} onClose={onClose} label={t("newTicket")}>
      <SheetScroll>
        <Title size="card">{t("newTicket")}</Title>
        <View style={st.form}>
          <Field label={t("subject")} value={subject} onChange={setSubject} placeholder={t("mueSettings:support.subject")} maxLength={300} returnKeyType="next" />
          <Chips wrap label={t("category")} value={category} onChange={setCategory} options={CATEGORIES.map(({ key, word }) => ({ key, label: t(word) }))} />
          <Field label={t("message")} value={body} onChange={setBody} placeholder={t("mueSettings:support.message")} maxLength={5000} multiline />
          <Button kind="action" wide icon="paper_plane_right-fill" busy={pending} disabled={!subject.trim() || !body.trim()} onPress={() => void run(undefined)}>{t("mueSettings:support.send")}</Button>
        </View>
      </SheetScroll>
    </Sheet>
  );
}

const st = StyleSheet.create({ form: { marginTop: 16, gap: 16 } });
