import { memo } from "react";
import { StyleSheet } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreGesture } from "@tentacle-tv/api-client";
import type { TitleSheetView } from "@tentacle-tv/core/generated/TitleSheetView";
import { Button, OptionRow, Title, Txt } from "@/kit";
import { toast } from "@/kit/shell";

interface DeleteConfirmProps {
  view: Pick<TitleSheetView, "id" | "name" | "kind">;
  onCancel: () => void;
  /** Supprimé : la feuille se referme, la fiche aussi. */
  onDeleted: () => void;
}

/** Supprimer de la bibliothèque : dit ce qui part, et ne le fait qu'au second geste. Le geste qui efface n'est jamais le premier. */
export const DeleteConfirm = memo(function DeleteConfirm({ view, onCancel, onDeleted }: DeleteConfirmProps) {
  const { t } = useTranslation("titleMobile");
  const refused = () => toast({ text: t("deleteRefused", { name: view.name }), icon: "warning_circle-bold" });
  const run = useCoreGesture({
    ask: (id: string) => ({ domain: "library", type: "deletionRun", ids: [id] }) as const,
    done: (summary) => {
      if (summary.removed.length === 0) { refused(); return; }
      toast({ text: t("deleted", { name: view.name }), icon: "check-bold" });
      onDeleted();
    },
    refused,
  });
  return (
    <>
      <Title size="card" lines={4}>{t("deleteTitle", { name: view.name })}</Title>
      <Txt tone="ink2" style={st.text}>{t("deleteWarning")}{view.kind === "Series" ? ` ${t("deleteSeries")}` : ""}</Txt>
      <Button onPress={onCancel} disabled={run.pending} wide style={st.cancel}>{t("cancel")}</Button>
      <OptionRow title={t("deleteConfirm")} icon="trash-regular" danger disabled={run.pending} onPress={() => void run.run(view.id)} />
    </>
  );
});

const st = StyleSheet.create({
  text: { marginTop: 10 },
  cancel: { marginTop: 20, marginBottom: 6 },
});
