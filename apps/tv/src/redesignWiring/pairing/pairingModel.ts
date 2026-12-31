import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { isPrivateIpv4 } from "@tentacle-tv/shared";
import type { CodeOrigin, CodeState, PairingStep } from "../../redesign/screens/pairing/pairingTypes";
import { serverHost } from "../../redesign/screens/pairing/readable";
import { greetingKey } from "../../redesign/screens/shared/greeting";
import type { PairingFlow } from "../../hooks/usePairingFlow";
import type { ShownCode } from "./shownCode";

/**
 * Ce que la vue du jumelage reçoit, tiré de l'automate (`usePairingFlow`) et
 * des deux codes (`useWelcomeCode`, `useKnownServerCode`).
 */

/** Un code tel que l'écran le montre. Avant la toute première réponse, il n'y a
 *  ni code ni échec : c'est encore un chargement. Le décompte n'y est pas, et
 *  l'objet est le même d'une seconde à l'autre : la vue ne se redessine que si
 *  ce qu'elle montre change. */
export function useCodeState({ failed, code, expired, qrLink, denied }: ShownCode): CodeState {
  return useMemo(() => {
    if (failed) return { status: "error" };
    if (code && expired) return { status: "expired", code };
    if (!code || !qrLink) return { status: "loading" };
    return { status: "active", code, qrLink, refused: denied };
  }, [failed, code, expired, qrLink, denied]);
}

const RELAY: CodeOrigin = { kind: "relay" };

/** Une adresse privée, ou un nom du réseau local : le serveur est ici. */
export function originOf(serverUrl: string): CodeOrigin {
  const name = serverHost(serverUrl);
  const host = name.split("/", 1)[0].replace(/:\d+$/, "").toLowerCase();
  const near = isPrivateIpv4(host) || host === "localhost" || host.endsWith(".local") || !host.includes(".");
  return { kind: near ? "near" : "away", name };
}

export function usePairingStep(flow: PairingFlow, codes: { relay: CodeState; server: CodeState }, serverUrl: string, avatarUri: string | undefined): PairingStep {
  const { step, serverUrl: url, testing: checking, serverError, account } = flow;
  const { username, password, signingIn, error } = flow.login;
  const { relay, server } = codes;
  const { t } = useTranslation("settingsMobile");
  return useMemo(() => {
    switch (step) {
      case "relayCode":
        return { kind: "relayCode", code: relay, origin: RELAY };
      case "manualCode":
        return { kind: "serverCode", code: server, origin: originOf(serverUrl) };
      case "manualServer":
        return { kind: "manualServer", url, checking, error: serverError };
      case "manualLogin":
        return { kind: "manualLogin", serverUrl, username, password, signingIn, error };
      case "success":
        return { kind: "success", title: t(greetingKey(new Date()), { name: account?.name ?? "" }), userName: account?.name ?? "", avatarUri };
    }
  }, [step, relay, server, serverUrl, url, checking, serverError, username, password, signingIn, error, account, avatarUri, t]);
}

/** « Bonsoir … » d'un compte Jellyfin ouvert en direct ; `null` tant que personne n'est entré. */
export function useGreetingStep(name: string | null, avatarUri: string | undefined): PairingStep | null {
  const { t } = useTranslation("settingsMobile");
  return useMemo(() => (name === null ? null : { kind: "success", title: t(greetingKey(new Date()), { name }), userName: name, avatarUri }), [name, avatarUri, t]);
}
