import { useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { OfflineReadyRow } from "@tentacle-tv/core/generated/OfflineReadyRow";
import { Button, Title, Txt } from "@/kit";
import { Sheet, SheetBody } from "@/kit/shell";
import { ConfirmSheet } from "@/quickConnect/ConfirmSheet";
import { setAutoDeleteAfterWatch } from "../engineApi";
import type { Say } from "../parts/words";
import { DeleteAfter, type DeleteDelay } from "./DeleteAfter";
import { removeTitles } from "./removeTitles";
import { hasAll, type Selection } from "./useSelection";

/** Ce qu'on fait de plusieurs titres à la fois : une feuille basse, ouverte tant qu'on choisit. */
export function SelectionBar({ selection, rows }: { selection: Selection; rows: readonly OfflineReadyRow[] }) {
  const { t } = useTranslation(["offline", "downloads"]);
  const { chosen, stop, toggle } = selection;
  const [sure, setSure] = useState(false);
  const [deleting, setDeleting] = useState(false);
  const every = useMemo(() => rows.flatMap((row) => row.files), [rows]);
  if (chosen === null) return null;
  const files = [...chosen];
  const whole = hasAll(chosen, every);
  const setDelay = (delay: DeleteDelay): void => {
    for (const file of files) setAutoDeleteAfterWatch(file, delay !== null, delay ?? 0);
    setDeleting(false);
    stop();
  };
  return (
    <View style={st.block}>
      <Txt kind="strong" num accessibilityLiveRegion="polite">{t("offline:selected", { count: files.length })}</Txt>
      <View style={st.gestures}>
        <Button size="small" onPress={() => toggle(every)}>{t(whole ? "offline:selectNone" : "offline:selectAll")}</Button>
        <Button size="small" icon="clock-regular" disabled={files.length === 0} onPress={() => setDeleting(true)}>{t("offline:deleteAfterShort")}</Button>
        <Button size="small" icon="trash-regular" disabled={files.length === 0} onPress={() => setSure(true)}>{t("offline:actionRemove")}</Button>
      </View>
      <Sheet visible={deleting} onClose={() => setDeleting(false)} label={t("offline:deleteAfterShort")}>
        <SheetBody>
          <Title size="card">{t("offline:selected", { count: files.length })}</Title>
          <DeleteAfter value={undefined} onChange={setDelay} />
        </SheetBody>
      </Sheet>
      <ConfirmSheet
        asked={sure ? { title: t("offline:bulkRemoveConfirmTitle", { count: files.length }), text: t("offline:bulkRemoveConfirmMessage"), confirm: t("offline:actionRemove") } : null}
        onConfirm={() => { void removeTitles(files, t as Say).then(stop); }}
        onClose={() => setSure(false)}
      />
    </View>
  );
}

const st = StyleSheet.create({
  block: { marginTop: 18, gap: 10 },
  gestures: { flexDirection: "row", flexWrap: "wrap", gap: 8 },
});
