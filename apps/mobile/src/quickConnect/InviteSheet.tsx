import { useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Button, Spinner, Title, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { AskedCard } from "./AskedCard";
import { DoneCard } from "./DoneCard";
import { ShownCode } from "./ShownCode";
import { useInvite } from "./useInvite";

/** « Connecter un téléphone » : la feuille montre un code, puis demande si c'est le bon appareil. Fermée, le code est mort. */
export function InviteSheet({ visible, onClose }: { visible: boolean; onClose: () => void }) {
  const { t } = useTranslation("quickConnect");
  // Le code meurt quand la feuille a fini de partir : elle ne se vide pas sous les yeux.
  const [gone, setGone] = useState(true);
  useEffect(() => { if (visible) setGone(false); }, [visible]);
  return (
    <Sheet visible={visible} onClose={onClose} onClosed={() => setGone(true)} label={t("invite.showWay")}>
      {visible || !gone ? <SheetScroll><Inviting onClose={onClose} /></SheetScroll> : null}
    </Sheet>
  );
}

function Inviting({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation("quickConnect");
  const { step, open, decide } = useInvite();
  if (step.kind === "asked") return <AskedCard request={step.request} invited said={step.said} answering={step.answering} onDecide={decide} />;
  if (step.kind === "done") return <DoneCard connected={step.connected} onClose={onClose} />;
  return (
    <View style={st.sheet}>
      <Title size="card">{t("invite.showWay")}</Title>
      {step.kind === "opening" ? <View style={st.wait}><Spinner tone="ink3" /></View> : null}
      {step.kind === "shown" ? (
        <ShownCode code={step.invite.code} qr={step.invite.qr} until={step.until} how={t(step.invite.qr ? "invite.orType" : "invite.codeOnly")} />
      ) : null}
      {step.kind === "over" ? (
        <View style={st.over} accessibilityLiveRegion="polite">
          <Txt kind="strong">{step.said}</Txt>
          {step.hint ? <Txt tone="ink2">{step.hint}</Txt> : null}
          <Button kind="action" wide onPress={open} style={st.again}>{t("newCode")}</Button>
        </View>
      ) : null}
    </View>
  );
}

const st = StyleSheet.create({
  sheet: { gap: 18 },
  wait: { height: 232, alignItems: "center", justifyContent: "center" },
  over: { gap: 6 },
  again: { marginTop: 14 },
});
