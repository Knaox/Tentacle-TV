/**
 * Se connecter EN DIRECT par le Quick Connect de Jellyfin : ce téléphone montre six chiffres, on les tape dans Jellyfin (ou
 * dans Tentacle déjà connecté à ce Jellyfin), et la session s'ouvre. C'est le geste des applications officielles, rien de plus.
 */
import { useCallback, useEffect, useReducer, useRef } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreEvent } from "@tentacle-tv/api-client";
import { failureText } from "@/auth/entry/entryWords";
import { rememberJellyfin } from "@/auth/entry/connect";
import type { JellyfinTarget } from "@/auth/entry/jellyfinTarget";
import { EngineRefusal } from "@/auth/signInFailure";
import { Bone, Button, Spinner, Txt } from "@/kit";
import { getAppSession } from "@/session/appSession";
import { askSession } from "@/session/engineSession";
import { RapidPage } from "./RapidPage";
import { ShownCode } from "./ShownCode";

type Phase = { kind: "asking" | "opening" } | { kind: "code"; code: string } | { kind: "over"; said: string };

export function JellyfinCodeScreen({ target }: { target: JellyfinTarget }) {
  const { t } = useTranslation(["auth", "pairing", "common"]);
  const router = useRouter();
  const [phase, tell] = useReducer((_: Phase, next: Phase) => next, { kind: "asking" });
  const turn = useRef(0);

  const ask = useCallback(async () => {
    const mine = ++turn.current;
    tell({ kind: "asking" });
    const answer = await askSession({ domain: "session", type: "quickConnectStart", baseUrl: target.baseUrl });
    if (turn.current !== mine) return;
    if (answer.ok) return tell({ kind: "code", code: answer.data.code });
    if (answer.code === "quick_connect_disabled") return tell({ kind: "over", said: t("auth:quickConnectDisabled") });
    const said = await failureText(new EngineRefusal(answer.code), "jellyfin", t);
    if (turn.current === mine) tell({ kind: "over", said });
  }, [target.baseUrl, t]);

  useCoreEvent("session", "quickConnect", ({ state }) => {
    if (state === "authorized") tell({ kind: "opening" });
    else tell({ kind: "over", said: t(state === "expired" ? "auth:quickConnectExpired" : "auth:quickConnectFailed") });
  });

  useEffect(() => {
    void ask();
    return () => {
      turn.current += 1;
      // La session s'est ouverte, et la garde a déjà quitté cette page : l'appareil retient ce Jellyfin.
      if (getAppSession().mode === "direct") void rememberJellyfin(target);
      else void askSession({ domain: "session", type: "quickConnectCancel" });
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps -- un code par visite
  }, []);

  const back = () => (router.canGoBack() ? router.back() : router.replace("/(auth)/login"));
  return (
    <RapidPage alone title={t("pairing:quick.nameJellyfin")} lead="" back={{ label: t("common:back"), onPress: back }}>
      <View style={st.form}>
        {phase.kind === "asking" ? <Bone height={72} radius={20} /> : null}
        {phase.kind === "code" ? (
          <ShownCode code={phase.code} qr={null} until={null} how={`${t("auth:quickConnectStep1")} ${t("auth:quickConnectStep2")}`} note={t("auth:quickConnectTentacle")} />
        ) : null}
        {phase.kind === "opening" ? <View style={st.line} accessibilityLiveRegion="polite"><Spinner tone="key" /><Txt kind="strong">{t("auth:signingIn")}</Txt></View> : null}
        {phase.kind === "over" ? (
          <>
            <View accessible accessibilityRole="alert" accessibilityLiveRegion="polite"><Txt tone="ink2">{phase.said}</Txt></View>
            <Button kind="action" wide onPress={() => void ask()}>{t("pairing:directNewCode")}</Button>
          </>
        ) : null}
        {phase.kind === "opening" ? null : <Button wide onPress={back}>{t("auth:usePasswordInstead")}</Button>}
      </View>
    </RapidPage>
  );
}

const st = StyleSheet.create({ form: { gap: 22, maxWidth: 460 }, line: { flexDirection: "row", alignItems: "center", gap: 14 } });
