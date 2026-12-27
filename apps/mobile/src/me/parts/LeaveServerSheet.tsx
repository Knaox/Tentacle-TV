import { useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Button, Title, Txt } from "@/kit";
import { Sheet, SheetBody } from "@/kit/shell";
import { haptic } from "@/utils/haptics";

interface LeaveServerSheetProps {
  visible: boolean;
  server: string;
  /** Combien de titres gardés sont liés à ce serveur. */
  titles: number;
  onClose: () => void;
  onLeave: (remove: boolean) => Promise<void>;
}

/** Changer de serveur : on le quitte. Ses titres gardés resteraient sur l'appareil sans que rien ne les montre : on choisit. */
export function LeaveServerSheet({ visible, server, titles, onClose, onLeave }: LeaveServerSheetProps) {
  const { t } = useTranslation(["profile", "offline"]);
  const [busy, setBusy] = useState<"keep" | "remove" | null>(null);
  const leave = async (remove: boolean) => {
    haptic("destructive");
    setBusy(remove ? "remove" : "keep");
    await onLeave(remove).finally(() => setBusy(null));
  };
  return (
    <Sheet visible={visible} onClose={onClose} label={t("profile:changeServerTitle")}>
      <SheetBody>
        <Title size="card">{t("profile:changeServerTitle")}</Title>
        <Txt kind="note" tone="ink3" style={st.server}>{server}</Txt>
        <Txt tone="ink2" style={st.text}>{titles > 0 ? t("offline:changeServerWithTitlesMessage", { count: titles }) : t("profile:changeServerMessage")}</Txt>
        <View style={st.actions}>
          <Button wide busy={busy === "keep"} disabled={busy === "remove"} onPress={() => void leave(false)}>{t(titles > 0 ? "offline:changeServerKeepTitles" : "profile:changeServerConfirm")}</Button>
          {titles > 0 ? <Button wide busy={busy === "remove"} disabled={busy === "keep"} onPress={() => void leave(true)}>{t("offline:changeServerRemoveTitles")}</Button> : null}
          <Button kind="quiet" wide onPress={onClose}>{t("profile:clearCacheCancel")}</Button>
        </View>
      </SheetBody>
    </Sheet>
  );
}

const st = StyleSheet.create({ server: { marginTop: 4 }, text: { marginTop: 10, marginBottom: 14 }, actions: { gap: 8 } });
