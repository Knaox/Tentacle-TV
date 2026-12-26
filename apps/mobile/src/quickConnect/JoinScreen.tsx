/**
 * « Connexion rapide », sur un appareil PAS ENCORE connecté : lire le code d'un appareil qui l'est (viser son QR code, ou
 * taper ses six chiffres), ou en montrer un. Rien à taper d'autre : la session s'ouvre dès que l'autre a dit oui, et la
 * garde de l'app mène à l'accueil. Le QR code porte l'adresse du serveur : le viseur marche avant même qu'on la connaisse.
 */
import { useEffect, useRef, useSyncExternalStore } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { Bone, Button, Panel, Spinner, Title, Txt, useKitSize } from "@/kit";
import { useServerUrl } from "@/providers/ServerUrlContext";
import { clock } from "./codeShape";
import { CodeField } from "./CodeField";
import type { JoinStep, Said } from "./joinSteps";
import { linkWaits, subscribeLink, takeLink } from "./pendingLink";
import { RapidPage } from "./RapidPage";
import { refusalText } from "./refusalWords";
import { ShownCode } from "./ShownCode";
import { useJoin } from "./useJoin";
import { useSecondsLeft } from "./useSecondsLeft";
import { VIEWFINDER, Viewfinder } from "./Viewfinder";

export function JoinScreen() {
  const { t } = useTranslation(["quickConnect", "common"]);
  const router = useRouter();
  const { wide } = useKitSize();
  const { serverUrl } = useServerUrl();
  const { step, scanned, typed, show, read } = useJoin(serverUrl);
  const ways = useCoreQuery(serverUrl ? { domain: "rapid", type: "ways", serverUrl } as const : null);
  // Sans serveur connu, on ne sait que viser ; un serveur d'avant, lui, ne sait que lire un code montré ici.
  const canType = ways.data?.join === true;
  const canShow = ways.data?.showCode === true;
  const onlyShow = canShow && !canType;

  const linked = useSyncExternalStore(subscribeLink, linkWaits, linkWaits);
  useEffect(() => {
    if (!linked) return;
    const link = takeLink();
    if (!link) return;
    read();
    scanned(link);
    // eslint-disable-next-line react-hooks/exhaustive-deps -- à l'arrivée d'un lien, une fois
  }, [linked]);

  // Rien à lire chez ce serveur : le code se montre d'emblée, une fois.
  const offered = useRef(false);
  useEffect(() => {
    if (!onlyShow || offered.current || step.kind !== "reading" || step.said) return;
    offered.current = true;
    show();
  }, [onlyShow, show, step]);

  const back = () => (router.canGoBack() ? router.back() : router.replace(serverUrl ? "/(auth)/login" : "/(auth)/server-setup"));
  const reading = step.kind === "reading" || step.kind === "joining";
  const lead = reading && !onlyShow ? t(serverUrl ? "quickConnect:phone.joinLead" : "quickConnect:phone.joinScanLead") : t("quickConnect:showCode");
  return (
    <RapidPage alone title={t("quickConnect:title")} lead={step.kind === "waiting" || step.kind === "opening" ? "" : lead} back={{ label: t("common:back"), onPress: back }}>
      {reading && serverUrl && ways.status === "loading" ? <Bone width={VIEWFINDER} height={VIEWFINDER} radius={34} /> : null}
      {reading && !(serverUrl && ways.status === "loading") && !onlyShow ? (
        <>
          <View style={wide ? null : st.middle}>
            <Viewfinder size={VIEWFINDER} reading={step.kind === "reading"} onText={scanned} instead={t(canType ? "quickConnect:phone.typeInstead" : "quickConnect:phone.addressInstead")} />
          </View>
          {step.kind === "joining" && !canType ? <View style={st.middle}><Spinner tone="ink3" /></View> : null}
          {step.kind === "reading" && step.said && !canType ? <SaidLine said={step.said} /> : null}
          {canType ? (
            <CodeField
              busy={step.kind === "joining"} error={step.kind === "reading" && step.said ? words(step.said, t) : null} keyboard="number-pad"
              help={t("quickConnect:phone.joinWhere")} onCode={typed} onChange={step.kind === "reading" && step.said ? read : undefined}
            />
          ) : <Txt kind="note" tone="ink3">{t("quickConnect:phone.joinWhere")}</Txt>}
          {canShow ? <Button wide onPress={show} style={st.form}>{t("quickConnect:phone.showCode")}</Button> : null}
          {serverUrl ? null : <Button wide onPress={back} style={st.form}>{t("quickConnect:typeAddress")}</Button>}
        </>
      ) : null}
      {reading ? null : <Pending step={step} canRead={!onlyShow} onShow={show} onRead={onlyShow ? back : read} />}
    </RapidPage>
  );
}

type Translate = (key: string, values?: Record<string, string | number>) => string;

function words(said: Said, t: Translate): string {
  if ("refusal" in said) return refusalText(said.refusal, t);
  if ("state" in said) return t(`quickConnect:states.${said.state}`);
  return t(said.notice === "request" ? "quickConnect:phone.requestHere" : "quickConnect:notQuickConnectQr");
}

function SaidLine({ said }: { said: Said }) {
  const { t } = useTranslation("quickConnect");
  return <View accessible accessibilityRole="alert" accessibilityLiveRegion="polite"><Txt kind="note" tone="bad">{words(said, t)}</Txt></View>;
}

/** Une demande est partie : ce qu'on attend, et de quoi en sortir. */
function Pending({ step, canRead, onShow, onRead }: { step: JoinStep; canRead: boolean; onShow: () => void; onRead: () => void }) {
  const { t } = useTranslation(["quickConnect", "common"]);
  if (step.kind === "waiting") return <Waiting name={step.joined.serverName} until={step.until} onCancel={onRead} />;
  if (step.kind === "opening") return <View style={st.line} accessibilityLiveRegion="polite"><Spinner tone="key" /><Txt kind="strong">{t("quickConnect:approving")}</Txt></View>;
  return (
    <View style={[st.form, st.showing]}>
      {step.kind === "showing" ? (
        <ShownCode
          code={step.code.code} qr={step.code.qr} until={step.until} how={t("quickConnect:showQr")}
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
            {[name && t("quickConnect:phone.waitingOn", { name }), t("quickConnect:expiresIn", { time: clock(seconds) })].filter(Boolean).join(", ")}
          </Txt>
        </View>
      </Panel>
      <Button wide onPress={onCancel} style={st.cancel}>{t("common:cancel")}</Button>
    </View>
  );
}

const st = StyleSheet.create({
  middle: { alignItems: "center" },
  form: { width: "100%", maxWidth: 460 },
  showing: { gap: 22 },
  asked: { gap: 12 },
  line: { flexDirection: "row", alignItems: "center", gap: 14 },
  grow: { flex: 1 },
  cancel: { marginTop: 16 },
});
