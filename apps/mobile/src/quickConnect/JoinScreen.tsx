/**
 * « Connexion rapide », sur un appareil PAS ENCORE connecté : lire le code d'un appareil qui l'est (viser son QR code, ou
 * taper ses six chiffres), ou en montrer un. Rien à taper d'autre : la session s'ouvre dès que l'autre a dit oui, et la
 * garde de l'app mène à l'accueil. Le QR code porte l'adresse du serveur : le viseur marche avant même qu'on la connaisse.
 */
import { useEffect, useRef } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { Bone, Button, Spinner, Txt, useKitSize } from "@/kit";
import { useServerUrl } from "@/providers/ServerUrlContext";
import { CodeField } from "./CodeField";
import { Invited, Pending } from "./JoinPending";
import { RapidPage } from "./RapidPage";
import { SaidLine, saidText } from "./SaidLine";
import { useJoin } from "./useJoin";
import { useScannedLink } from "./useScannedLink";
import { VIEWFINDER, Viewfinder } from "./Viewfinder";

export function JoinScreen() {
  const { t } = useTranslation(["quickConnect", "common"]);
  const router = useRouter();
  const { pad } = useKitSize();
  const { serverUrl } = useServerUrl();
  const { step, scanned, linked, accept, typed, show, read } = useJoin(serverUrl);
  const ways = useCoreQuery(serverUrl ? { domain: "rapid", type: "ways", serverUrl } as const : null);
  // Sans serveur connu, on ne sait que viser ; un serveur d'avant, lui, ne sait que lire un code montré ici.
  const canType = ways.data?.join === true;
  const canShow = ways.data?.showCode === true;
  const onlyShow = canShow && !canType;

  useScannedLink(linked);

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
    <RapidPage alone title={t("quickConnect:title")} lead={step.kind === "waiting" || step.kind === "opening" || step.kind === "invited" ? "" : lead} back={{ label: t("common:back"), onPress: back }}>
      {reading && serverUrl && ways.status === "loading" ? <Bone width={VIEWFINDER} height={VIEWFINDER} radius={34} /> : null}
      {reading && !(serverUrl && ways.status === "loading") && !onlyShow ? (
        <>
          <View style={pad ? null : st.middle}>
            <Viewfinder size={VIEWFINDER} reading={step.kind === "reading"} onText={scanned} instead={t(canType ? "quickConnect:phone.typeInstead" : "quickConnect:phone.addressInstead")} />
          </View>
          {step.kind === "joining" && !canType ? <View style={st.middle}><Spinner tone="ink3" /></View> : null}
          {step.kind === "reading" && step.said && !canType ? <SaidLine said={step.said} /> : null}
          {canType ? (
            <CodeField
              busy={step.kind === "joining"} error={step.kind === "reading" && step.said ? saidText(step.said, t) : null} keyboard="number-pad"
              help={t("quickConnect:phone.joinWhere")} onCode={typed} onChange={step.kind === "reading" && step.said ? read : undefined}
            />
          ) : <Txt kind="note" tone="ink3">{t("quickConnect:phone.joinWhere")}</Txt>}
          {canShow ? <Button wide onPress={show} style={st.form}>{t("quickConnect:phone.showCode")}</Button> : null}
          {serverUrl ? null : <Button wide onPress={back} style={st.form}>{t("quickConnect:typeAddress")}</Button>}
        </>
      ) : null}
      {/* Un serveur qui ne sait que lire un code : le refus d'un lien se dit, et le code se redemande. */}
      {step.kind === "reading" && step.said && onlyShow ? <><SaidLine said={step.said} /><Button wide onPress={show} style={st.form}>{t("quickConnect:phone.showCode")}</Button></> : null}
      {step.kind === "invited" ? <Invited serverUrls={step.serverUrls} onAccept={accept} onCancel={read} /> : null}
      {reading || step.kind === "invited" ? null : <Pending step={step} canRead={!onlyShow} onShow={show} onRead={onlyShow ? back : read} />}
    </RapidPage>
  );
}

const st = StyleSheet.create({ middle: { alignItems: "center" }, form: { width: "100%", maxWidth: 460 } });
