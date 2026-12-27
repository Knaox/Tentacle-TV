import { useState } from "react";
import { StyleSheet, View } from "react-native";
import { Button, Icon, Panel, Txt } from "@/kit";
import { useFamilyWords } from "./familyWords";
import { PinSheet } from "./PinSheet";

/** « Posez votre code » en tête de la page, tant qu'il manque : elle s'en va d'elle-même une fois le code posé. */
export function FamilyPinAdvice() {
  const { t } = useFamilyWords();
  const [open, setOpen] = useState(false);
  return (
    <>
      <Panel loose style={st.card}>
        <View style={st.row}>
          <Icon name="lock-regular" size={22} tone="key" />
          <View style={st.words}>
            <Txt kind="strong">{t("family:pinSuggest.title")}</Txt>
            <Txt kind="note" tone="ink2">{t("family:pinSuggest.body")}</Txt>
          </View>
        </View>
        <Button wide onPress={() => setOpen(true)}>{t("family:pinSuggest.set")}</Button>
      </Panel>
      <PinSheet visible={open} hasPin={false} onClose={() => setOpen(false)} />
    </>
  );
}

const st = StyleSheet.create({
  card: { marginTop: 20, gap: 16, maxWidth: 760 },
  row: { flexDirection: "row", gap: 14 },
  words: { flex: 1, gap: 4 },
});
