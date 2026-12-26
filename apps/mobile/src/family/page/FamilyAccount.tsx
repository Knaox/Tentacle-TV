import { useState } from "react";
import { StyleSheet, View } from "react-native";
import type { FamilyPage } from "@tentacle-tv/core/generated/FamilyPage";
import { Panel, Row, Txt } from "@/kit";
import { useConfirm } from "./ConfirmSheet";
import { useFamilyWords } from "./familyWords";
import { PinSheet } from "./PinSheet";
import { useFamilyGesture } from "./useFamilyGesture";

/** Ce qui ne regarde que soi : son code, partir, ou tout défaire. */
export function FamilyAccount({ page }: { page: FamilyPage }) {
  const { t } = useFamilyWords();
  const [pin, setPin] = useState(false);
  const { ask, sheet } = useConfirm();
  const gesture = useFamilyGesture();
  const { ownPin } = page;
  if (!ownPin && !page.canLeave && !page.canDissolve) return null;
  const leave = () => ask({
    title: t("familyWeb:confirm.leaveTitle", { owner: page.ownerName ?? "" }), text: t("familyWeb:confirm.leaveBody"), action: t("familyWeb:confirm.leaveAction"),
    run: () => gesture.run({ domain: "family", type: "familyLeave", familyId: page.familyId }),
  });
  const dissolve = () => ask({
    title: t("familyWeb:confirm.dissolveTitle"), text: t(page.direct ? "familyDirect:dissolveConfirm" : "familyWeb:confirm.dissolveBody"),
    action: t("familyWeb:confirm.dissolveAction"), understood: t("familyWeb:confirm.dissolveCheck"),
    run: () => gesture.run({ domain: "family", type: "familyDissolve" }),
  });
  return (
    <View style={st.account}>
      <Panel>
        {ownPin ? (
          <Row
            title={t("familyWeb:myPin.title")} note={t("familyMobile:page.pinNote")} value={t(ownPin.hasPin ? "familyMobile:page.pinActive" : "familyMobile:page.pinNone")}
            onPress={() => setPin(true)} testID="family-own-pin"
          />
        ) : null}
        {page.canLeave ? <Row title={t("familyWeb:shared.leave")} note={t("familyWeb:shared.leaveHint")} danger plain onPress={leave} /> : null}
        {page.canDissolve ? <Row title={t("familyWeb:danger.dissolve")} note={t("familyWeb:danger.dissolveHint")} danger plain onPress={dissolve} testID="family-dissolve" /> : null}
      </Panel>
      {/* Sans serveur, le code est un rideau : on le dit, sans promettre un coffre. */}
      {page.direct && ownPin ? <Txt kind="note" tone="ink3" style={st.curtain}>{t("familyDirect:security")}</Txt> : null}
      <PinSheet visible={pin} hasPin={ownPin?.hasPin ?? false} onClose={() => setPin(false)} />
      {sheet}
    </View>
  );
}

const st = StyleSheet.create({
  account: { marginTop: 26, maxWidth: 760 },
  curtain: { marginTop: 12, marginHorizontal: 4 },
});
