import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { hostOf } from "@/auth/entry/entryWords";
import { Bone, Button, Panel, Spinner, Title, Txt } from "@/kit";
import { clock } from "./codeShape";
import type { JoinStep } from "./joinSteps";
import { SaidLine } from "./SaidLine";
import { ShownCode } from "./ShownCode";
import { useSecondsLeft } from "./useSecondsLeft";

/** Un lien nous invite quelque part : OÙ, en toutes lettres, avant que rien ne parte. */
export function Invited({ serverUrls, onAccept, onCancel }: { serverUrls: string[]; onAccept: () => void; onCancel: () => void }) {
  const { t } = useTranslation(["quickConnect", "common"]);
  return (
    <View style={[st.form, st.showing]}>
      <Panel loose>
        <View style={st.asked}>
          <Title size="card">{t("quickConnect:phone.linkTitle")}</Title>
          {serverUrls.map((url) => <Txt key={url} kind="strong" tone="key">{hostOf(url)}</Txt>)}
          <Txt tone="ink2">{t("quickConnect:phone.linkText")}</Txt>
        </View>
      </Panel>
      <View style={st.gestures}>
        <Button kind="action" wide onPress={onAccept}>{t("quickConnect:phone.linkGo")}</Button>
        <Button wide onPress={onCancel}>{t("common:cancel")}</Button>
      </View>
    </View>
  );
}

/** Une demande est partie : ce qu'on attend, et de quoi en sortir. */
export function Pending({ step, canRead, onShow, onRead }: { step: JoinStep; canRead: boolean; onShow: () => void; onRead: () => void }) {
  const { t } = useTranslation(["quickConnect", "common"]);
  if (step.kind === "waiting") return <Waiting name={step.joined.serverName} until={step.until} onCancel={onRead} />;
  if (step.kind === "opening") return <View style={st.line} accessibilityLiveRegion="polite"><Spinner tone="key" /><Txt kind="strong">{t("quickConnect:approving")}</Txt></View>;
  return (
    <View style={[st.form, st.showing]}>
      {step.kind === "showing" ? (
        <ShownCode
          code={step.code.code} qr={step.code.qr} until={step.until} how={t("quickConnect:phone.showQr")}
          note={step.code.via === "relay" ? t("quickConnect:relayNote") : step.code.serverName && t("quickConnect:phone.waitingOn", { name: step.code.serverName })}
        />
      ) : null}
      {step.kind === "asking" ? <Bone width={232} height={232} radius={26} /> : null}
      {step.kind === "over" ? <SaidLine said={step.said} /> : null}
      {step.kind === "over" ? <Button kind="action" wide onPress={onShow}>{t("quickConnect:newCode")}</Button> : null}
      <Button wide onPress={onRead}>{t(canRead ? "quickConnect:phone.readCode" : "quickConnect:usePassword")}</Button>
    </View>
  );
}

function Waiting({ name, until, onCancel }: { name: string | null; until: number; onCancel: () => void }) {
  const { t } = useTranslation(["quickConnect", "common"]);
  const seconds = useSecondsLeft(until);
  return (
    <View style={st.form} accessibilityLiveRegion="polite">
      <Panel loose>
        <View style={st.asked}>
          <View style={st.line}><Spinner tone="key" /><Title size="card" style={st.grow}>{t("quickConnect:phone.confirmThere")}</Title></View>
          <Txt tone="ink2">{t("quickConnect:phone.confirmThereHint")}</Txt>
          <Txt kind="note" tone="ink3" num>
            {[name && t("quickConnect:phone.waitingOn", { name }), t("quickConnect:expiresIn", { time: clock(seconds) })].filter(Boolean).join("\n")}
          </Txt>
        </View>
      </Panel>
      <Button wide onPress={onCancel} style={st.cancel}>{t("common:cancel")}</Button>
    </View>
  );
}

const st = StyleSheet.create({
  form: { width: "100%", maxWidth: 460 },
  showing: { gap: 22 },
  gestures: { gap: 10 },
  asked: { gap: 12 },
  line: { flexDirection: "row", alignItems: "center", gap: 14 },
  grow: { flex: 1 },
  cancel: { marginTop: 16 },
});
