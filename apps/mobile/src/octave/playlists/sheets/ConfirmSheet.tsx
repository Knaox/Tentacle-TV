/** Octave mobile — un geste qui ne se rattrape pas, demandé avant : ce qui va se passer, le faire, ou y renoncer. */
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Button, Txt, type IconName } from "@/kit";
import { SheetBody } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import { SheetHead } from "../../pages/ui/SheetHead";

interface ConfirmProps {
  title: string;
  text: string;
  confirm: string;
  icon: IconName;
  busy?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}

export function ConfirmBody({ title, text, confirm, icon, busy, onConfirm, onCancel }: ConfirmProps) {
  const { t } = useTranslation("music");
  return (
    <SheetBody>
      <SheetHead title={title} />
      <Txt tone="ink2">{text}</Txt>
      <View style={st.actions}>
        <Button kind="action" size="big" wide icon={icon} busy={busy} onPress={() => { haptic("destructive"); onConfirm(); }}>{confirm}</Button>
        <Button wide onPress={onCancel}>{t("playlistManage.cancel")}</Button>
      </View>
    </SheetBody>
  );
}

const st = StyleSheet.create({ actions: { marginTop: 22, gap: 10 } });
