import { useEffect } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Button, Title, Txt } from "@/kit";
import { Sheet, SheetBody } from "@/kit/shell";
import { useDataSaverActive, useDataSaverSetting } from "./useDataSaver";

/** Pourquoi l'économie est active, ce qu'elle change, quand elle s'arrête, et comment la couper ici. */
export function DataSaverSheet({ visible, onClose }: { visible: boolean; onClose: () => void }) {
  const { t } = useTranslation(["downloads", "offline"]);
  const active = useDataSaverActive();
  const { setting, setSetting } = useDataSaverSetting();
  // Plus rien à expliquer une fois le mode éteint.
  useEffect(() => {
    if (visible && !active) onClose();
  }, [visible, active, onClose]);
  return (
    <Sheet visible={visible} onClose={onClose} label={t("downloads:saverPopoverTitle")}>
      <SheetBody>
        <Title size="card">{t("downloads:saverPopoverTitle")}</Title>
        <Txt tone="ink2" style={st.text}>{t(setting === "on" ? "downloads:saverForcedReason" : "offline:saverAutoReason")}</Txt>
        <Txt kind="note" tone="ink3" style={st.text}>{t("downloads:saverEffects")}</Txt>
        {setting === "auto" ? <Txt kind="note" tone="ink3" style={st.text}>{t("downloads:saverAutoHint")}</Txt> : null}
        <View style={st.gestures}>
          <Button wide onPress={() => { onClose(); setSetting("off"); }}>{t("downloads:saverDisable")}</Button>
        </View>
      </SheetBody>
    </Sheet>
  );
}

const st = StyleSheet.create({ text: { marginTop: 8 }, gestures: { marginTop: 20 } });
