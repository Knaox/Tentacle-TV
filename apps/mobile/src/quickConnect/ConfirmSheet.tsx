import { useRef } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Button, Title, Txt } from "@/kit";
import { Sheet, SheetBody } from "@/kit/shell";

interface Asked { title: string; text: string; confirm: string }

interface ConfirmSheetProps {
  /** Ce qu'on s'apprête à faire ; `null` : la feuille est fermée. */
  asked: Asked | null;
  onConfirm: () => void;
  onClose: () => void;
}

/** Une question avant un geste qu'il faudrait refaire devant l'autre appareil pour l'annuler. */
export function ConfirmSheet({ asked, onConfirm, onClose }: ConfirmSheetProps) {
  const { t } = useTranslation("common");
  // La feuille garde ses mots pendant qu'elle s'en va.
  const words = useRef(asked);
  if (asked) words.current = asked;
  const shown = words.current;
  return (
    <Sheet visible={asked !== null} onClose={onClose} label={shown?.title}>
      {shown ? (
        <SheetBody>
          <Title size="card" lines={3}>{shown.title}</Title>
          <Txt tone="ink2" style={st.text}>{shown.text}</Txt>
          <View style={st.gestures}>
            <Button kind="action" wide onPress={() => { onConfirm(); onClose(); }}>{shown.confirm}</Button>
            <Button wide onPress={onClose}>{t("cancel")}</Button>
          </View>
        </SheetBody>
      ) : null}
    </Sheet>
  );
}

const st = StyleSheet.create({ text: { marginTop: 8 }, gestures: { marginTop: 20, gap: 10 } });
