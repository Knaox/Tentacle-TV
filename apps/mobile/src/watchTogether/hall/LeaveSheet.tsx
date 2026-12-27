import { memo, useState } from "react";
import { StyleSheet } from "react-native";
import { useTranslation } from "react-i18next";
import { Button, ButtonRow, Title } from "@/kit";
import { Sheet, SheetBody, toast } from "@/kit/shell";
import { doInRoom } from "../session/roomDoor";

/** Partir se confirme : pour revenir, il faudrait être réinvité. */
export const LeaveSheet = memo(function LeaveSheet({ visible, onClose, onLeft }: { visible: boolean; onClose: () => void; onLeft?: () => void }) {
  const { t } = useTranslation("watchTogether");
  const [busy, setBusy] = useState(false);
  const leave = async () => {
    setBusy(true);
    const left = await doInRoom({ type: "sessionLeave" });
    setBusy(false);
    onClose();
    if (!left) return;
    toast({ text: t("hallLeft"), icon: "sign_out-regular" });
    onLeft?.();
  };
  return (
    <Sheet visible={visible} onClose={onClose} label={t("leaveGroup")}>
      <SheetBody>
        <Title size="card" style={st.title}>{t("leaveGroup")}</Title>
        <ButtonRow>
          <Button onPress={onClose}>{t("cancel")}</Button>
          <Button kind="action" busy={busy} onPress={() => void leave()} testID="wt-leave-confirm">{t("hallLeave")}</Button>
        </ButtonRow>
      </SheetBody>
    </Sheet>
  );
});

const st = StyleSheet.create({ title: { marginBottom: 20 } });
