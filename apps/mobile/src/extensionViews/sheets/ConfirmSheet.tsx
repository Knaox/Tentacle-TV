/** Confirmer un geste : ce qu'il va faire, dans les mots de la vue, ce qu'elle demande de préciser, et une sortie d'abord. */
import { memo, useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Button, Title, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import type { Pending } from "../act/useActs";
import { FieldView } from "../fields/FieldView";
import { missesOne, sentValues } from "../fields/values";
import type { ViewValue } from "../types";

interface ConfirmSheetProps { pending: Pending | null; onSettle: (values: Record<string, ViewValue> | null) => void }

export const ConfirmSheet = memo(function ConfirmSheet({ pending, onSettle }: ConfirmSheetProps) {
  const { t } = useTranslation("extensionViews");
  // La feuille garde ses mots le temps de descendre.
  const [shown, setShown] = useState<Pending | null>(null);
  const [edited, setEdited] = useState<Record<string, ViewValue>>({});
  useEffect(() => { if (pending) { setShown(pending); setEdited({}); } }, [pending]);
  const confirm = (pending ?? shown)?.action.confirm;
  const fields = confirm?.fields ?? [];
  return (
    <Sheet visible={pending !== null} onClose={() => onSettle(null)} label={confirm?.title}>
      {confirm ? (
        <SheetScroll>
          <Title size="card" lines={4}>{confirm.title}</Title>
          {confirm.text ? <Txt tone="ink2" style={st.text}>{confirm.text}</Txt> : null}
          {fields.length > 0 ? (
            <View style={st.fields}>
              {fields.map((field) => <FieldView key={field.key} field={field} value={field.key in edited ? edited[field.key] : field.value} onChange={(value) => setEdited((was) => ({ ...was, [field.key]: value }))} />)}
            </View>
          ) : null}
          <View style={st.actions}>
            <Button kind={(pending ?? shown)?.action.tone === "danger" ? "plain" : "action"} wide disabled={missesOne(fields, edited)} onPress={() => onSettle(sentValues(fields, edited))}>{confirm.confirm}</Button>
            <Button wide kind="quiet" onPress={() => onSettle(null)}>{t("back")}</Button>
          </View>
        </SheetScroll>
      ) : null}
    </Sheet>
  );
});

const st = StyleSheet.create({ text: { marginTop: 8 }, fields: { gap: 18, marginTop: 20 }, actions: { gap: 6, marginTop: 24 } });
