/** Octave mobile — « déjà dans la playlist » : on demande avant d'ajouter en double, pour un titre ou pour un lot. */
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Button, Txt } from "@/kit";
import { Sheet, SheetBody } from "@/kit/shell";
import { answerDuplicates, useDuplicateAsk, type DuplicateAsk } from "../../gestures/duplicateAsk";
import { SheetHead } from "../ui/SheetHead";
import { useLastValue } from "../ui/useLastValue";

const cancel = () => answerDuplicates("cancel");

function Question({ ask }: { ask: DuplicateAsk }) {
  const { t } = useTranslation("music");
  const { title, duplicates, total, playlist: name } = ask;
  const allThere = duplicates >= total;
  const text = title !== null ? t("playlist.duplicateMessage", { title, name })
    : allThere ? t("selection.allDuplicates", { count: total, name }) : t("selection.someDuplicates", { count: duplicates, total, name });
  return (
    <SheetBody>
      <SheetHead title={t("playlist.duplicateTitle")} />
      <Txt tone="ink2">{text}</Txt>
      <View style={st.actions}>
        {allThere ? null : <Button kind="action" size="big" wide onPress={() => answerDuplicates("skip")}>{t("selection.skipDuplicates")}</Button>}
        <Button kind={allThere ? "action" : "plain"} size="big" wide onPress={() => answerDuplicates("all")}>{t("playlist.duplicateConfirm")}</Button>
        <Button kind="quiet" wide onPress={cancel}>{t("playlist.duplicateCancel")}</Button>
      </View>
    </SheetBody>
  );
}

export function DuplicateSheets() {
  const ask = useDuplicateAsk();
  const shown = useLastValue(ask);
  return <Sheet visible={ask !== null} onClose={cancel}>{shown ? <Question ask={shown} /> : null}</Sheet>;
}

const st = StyleSheet.create({ actions: { marginTop: 22, gap: 10 } });
