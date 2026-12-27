/** Octave mobile — « déjà dans la playlist » : on demande avant d'ajouter en double, pour un titre ou pour un lot. */
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { answerBulkDuplicates, answerDuplicate, useBulkDuplicateAsk, useDuplicateAsk } from "@tentacle-tv/api-client";
import { Button, Txt } from "@/kit";
import { Sheet, SheetBody } from "@/kit/shell";
import { SheetHead } from "../ui/SheetHead";
import { useLastValue } from "../ui/useLastValue";

interface QuestionProps { text: string; onAll: () => void; onSkip?: () => void; onCancel: () => void }

function Question({ text, onAll, onSkip, onCancel }: QuestionProps) {
  const { t } = useTranslation("music");
  return (
    <SheetBody>
      <SheetHead title={t("playlist.duplicateTitle")} />
      <Txt tone="ink2">{text}</Txt>
      <View style={st.actions}>
        {onSkip ? <Button kind="action" size="big" wide onPress={onSkip}>{t("selection.skipDuplicates")}</Button> : null}
        <Button kind={onSkip ? "plain" : "action"} size="big" wide onPress={onAll}>{t("playlist.duplicateConfirm")}</Button>
        <Button kind="quiet" wide onPress={onCancel}>{t("playlist.duplicateCancel")}</Button>
      </View>
    </SheetBody>
  );
}

export function DuplicateSheets() {
  const { t } = useTranslation("music");
  const one = useDuplicateAsk();
  const many = useBulkDuplicateAsk();
  const track = useLastValue(one);
  const lot = useLastValue(many);
  const allThere = lot !== null && lot.duplicates >= lot.total;
  const cancelOne = () => answerDuplicate(false);
  const cancelMany = () => answerBulkDuplicates("cancel");
  return (
    <>
      <Sheet visible={one !== null} onClose={cancelOne}>
        {track ? <Question text={t("playlist.duplicateMessage", { title: track.title, name: track.playlist })} onAll={() => answerDuplicate(true)} onCancel={cancelOne} /> : null}
      </Sheet>
      <Sheet visible={many !== null} onClose={cancelMany}>
        {lot ? (
          <Question
            text={allThere ? t("selection.allDuplicates", { count: lot.total, name: lot.playlist }) : t("selection.someDuplicates", { count: lot.duplicates, total: lot.total, name: lot.playlist })}
            onAll={() => answerBulkDuplicates("all")} onSkip={allThere ? undefined : () => answerBulkDuplicates("skip")} onCancel={cancelMany}
          />
        ) : null}
      </Sheet>
    </>
  );
}

const st = StyleSheet.create({ actions: { marginTop: 22, gap: 10 } });
