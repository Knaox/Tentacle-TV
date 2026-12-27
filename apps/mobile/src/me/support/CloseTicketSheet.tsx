import { useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreGesture } from "@tentacle-tv/api-client";
import { Button, Field, Title } from "@/kit";
import { Sheet, SheetBody } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import { useRefused } from "../parts/useRefused";

/** Fermer son ticket, en disant pourquoi : le motif part dans le fil, et l'administrateur en est prévenu. */
export function CloseTicketSheet({ id, visible, onClose }: { id: string; visible: boolean; onClose: () => void }) {
  const { t } = useTranslation(["tickets", "common"]);
  const [reason, setReason] = useState("");
  const { run, pending } = useCoreGesture({
    ask: () => ({ domain: "community", type: "ticketClose", id, reason: reason.trim() }),
    done: () => { haptic("success"); setReason(""); onClose(); },
    refused: useRefused(),
  });
  return (
    <Sheet visible={visible} onClose={onClose} label={t("closeTicket")}>
      <SheetBody>
        <Title size="card">{t("closeTicket")}</Title>
        <View style={st.form}>
          <Field label={t("closeReasonLabel")} value={reason} onChange={setReason} placeholder={t("closeReasonPlaceholder")} maxLength={2000} multiline />
          <Button wide busy={pending} disabled={!reason.trim()} onPress={() => void run(undefined)}>{t("closeConfirm")}</Button>
          <Button kind="quiet" wide onPress={onClose}>{t("common:cancel")}</Button>
        </View>
      </SheetBody>
    </Sheet>
  );
}

const st = StyleSheet.create({ form: { marginTop: 14, gap: 10 } });
