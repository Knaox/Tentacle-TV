import { useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { Button, Title, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { PinSetup } from "../page/PinSetup";
import { useFamilyWords } from "../page/familyWords";

interface PinInviteSheetProps {
  visible: boolean;
  /** Juste après avoir rejoint la famille de quelqu'un : son nom. */
  owner?: string | null;
  onLater: () => void;
  /** Fermée sans réponse, ou le code posé. */
  onClose: () => void;
}

/** « Posez votre code PIN » : pourquoi, puis le pavé, dans la même feuille. */
export function PinInviteSheet({ visible, owner, onLater, onClose }: PinInviteSheetProps) {
  const { t } = useFamilyWords();
  const [setting, setSetting] = useState(false);
  useEffect(() => { if (visible) setSetting(false); }, [visible]);
  const title = owner ? t("family:pinSuggest.joinedTitle", { owner }) : t("family:pinSuggest.title");
  return (
    <Sheet visible={visible} onClose={onClose} label={title}>
      <SheetScroll>
        <Title size="card">{setting ? t("familyWeb:pin.titleSelf") : title}</Title>
        <Txt tone="ink2" style={st.text}>{setting ? t("familyWeb:pin.hint") : t(owner ? "family:pinSuggest.joinedBody" : "family:pinSuggest.body")}</Txt>
        {setting ? <PinSetup hasPin={false} onDone={onClose} onBack={() => setSetting(false)} /> : (
          <>
            <Txt kind="note" tone="ink3">{t("family:pinSuggest.why")}</Txt>
            <View style={st.actions}>
              <Button kind="action" wide onPress={() => setSetting(true)} testID="pin-invite-set">{t("family:pinSuggest.set")}</Button>
              <Button kind="quiet" wide onPress={onLater}>{t("family:pinSuggest.later")}</Button>
            </View>
          </>
        )}
      </SheetScroll>
    </Sheet>
  );
}

const st = StyleSheet.create({
  text: { marginTop: 8, marginBottom: 16 },
  actions: { marginTop: 22, gap: 8 },
});
