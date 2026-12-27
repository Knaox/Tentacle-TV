import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { AdminGroupCard } from "@tentacle-tv/core/generated/AdminGroupCard";
import type { AdminSessionCard } from "@tentacle-tv/core/generated/AdminSessionCard";
import { Button, Title, Txt } from "@/kit";
import { Sheet, SheetBody } from "@/kit/shell";
import { useLast } from "../parts/useLast";

export type StopTarget = { kind: "session"; card: AdminSessionCard } | { kind: "group"; room: AdminGroupCard };

/** Arrêter se confirme : c'est la soirée de quelqu'un. */
export function StopSheet({ target, onClose, onStop }: { target: StopTarget | null; onClose: () => void; onStop: (target: StopTarget) => void }) {
  const { t } = useTranslation("sessions");
  const shown = useLast(target);
  if (!shown) return null;
  const words = wordsOf(shown);
  return (
    <Sheet visible={target !== null} onClose={onClose} label={words.title}>
      <SheetBody>
        <Title size="card">{words.title}</Title>
        <Txt tone="ink2" style={st.text}>{words.text}</Txt>
        <View style={st.actions}>
          <Button wide icon="stop-regular" onPress={() => { onClose(); onStop(shown); }}>{words.confirm}</Button>
          <Button kind="quiet" wide onPress={onClose}>{t("cancel")}</Button>
        </View>
      </SheetBody>
    </Sheet>
  );

  function wordsOf(what: StopTarget) {
    if (what.kind === "session") {
      const { userName, app, appText } = what.card;
      return { title: t("stopConfirm"), text: t("stopConfirmBody", { name: userName, device: app.device ?? appText }), confirm: t("confirmStop") };
    }
    const { closing, members } = what.room;
    const count = members.length;
    return {
      title: t(closing ? "stopAllCloseConfirm" : "stopAllConfirm"),
      text: t(closing ? "stopAllCloseBody" : "stopAllConfirmBody", { count }),
      confirm: t(closing ? "confirmStop" : "stopAll"),
    };
  }
}

const st = StyleSheet.create({ text: { marginTop: 8, marginBottom: 16 }, actions: { gap: 8 } });
