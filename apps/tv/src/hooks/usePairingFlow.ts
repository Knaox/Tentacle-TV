import { useCallback, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { checkServerDatabase, reportDatabaseState, setPreferencesToken, useJellyfinClient, useTentacleConfig } from "@tentacle-tv/api-client";
import type { RelayStatusResponse } from "@tentacle-tv/api-client";
import { uiLanguage, verifyServer } from "@tentacle-tv/shared";
import type { PairingFlowStep } from "@tentacle-tv/tv-core";
import type { PairingLanguage, ServerError, ServerErrorKey } from "../redesign/screens/pairing/pairingTypes";
import { applyBackendUrl } from "../lib/backendUrls";
import { forgetDirectAccounts, holdsDirectAccounts } from "../auth/directEnd";
import { notifySessionChanged } from "../auth/sessionEvents";
import type { PairedAccount } from "./usePairingCode";
import { usePasswordLogin } from "./usePasswordLogin";

/**
 * L'automate du jumelage — l'écran n'en garde que le rendu. L'app s'ouvre sur
 * le QR code du relais ; de là, le serveur saisi à la main → l'identifiant et le
 * mot de passe (le QR code de ce serveur en recours) ; puis « Bonsoir … », et
 * « Continuer » entre dans l'app (`onPaired`).
 */

const SERVER_ERROR_KEYS: readonly ServerErrorKey[] = [
  "invalidUrl",
  "connectionTimeout",
  "apiNotFound",
  "serverHttpError",
  "cannotReachServer",
  "serverNotFoundRetry",
];

const toServerError = (key: string | undefined, params?: Record<string, string>): ServerError => ({
  key: SERVER_ERROR_KEYS.find((known) => known === key) ?? "serverNotFoundRetry",
  params,
});

/** La sonde du serveur livré par le relais ne retient jamais le succès. */
const HEALTH_TIMEOUT_MS = 4000;

/** `initial` : l'étape où l'écran s'ouvre — le QR code du relais, sauf une connexion à un Jellyfin déjà choisi. */
export function usePairingFlow(onPaired: () => void, initial: PairingFlowStep = "relayCode") {
  const { i18n } = useTranslation();
  const { storage } = useTentacleConfig();
  const jellyfinClient = useJellyfinClient();

  const [step, setStep] = useState<PairingFlowStep>(initial);
  const [account, setAccount] = useState<{ id: string; name: string } | null>(null);
  const [serverUrl, setServerUrl] = useState("");
  const [testing, setTesting] = useState(false);
  const [serverError, setServerError] = useState<ServerError | null>(null);

  const language: PairingLanguage = uiLanguage(i18n.language);
  const changeLanguage = useCallback((next: string) => {
    i18n.changeLanguage(next);
    storage.setItem("tentacle_language", next);
  }, [i18n, storage]);

  // « Continuer », une seule fois : l'entrée dans l'app interroge le serveur.
  const entering = useRef(false);
  const enter = useCallback(() => {
    if (entering.current) return;
    entering.current = true;
    onPaired();
  }, [onPaired]);

  /** Un jumelage NEUF repart d'un état de lecture directe PROPRE : sans cette
   *  purge, le jeton Jellyfin d'un ANCIEN jumelage pouvait ressortir → 401 sur
   *  le flux alors que le jumelage venait d'être fait. `DirectStreamingSync`
   *  refournit le jeton frais du backend au prochain passage (~2 s). */
  const resetDirectStreaming = useCallback(() => {
    storage.removeItem("tentacle_jellyfin_token");
    storage.removeItem("tentacle_jellyfin_url");
    jellyfinClient.setDirectStreaming(null);
  }, [storage, jellyfinClient]);

  /** Le compte confirmé : la session s'écrit, le succès s'affiche — une fois,
   *  même si la confirmation revient au sondage suivant. */
  const paired = useRef(false);
  const adopt = useCallback(async (confirmed: PairedAccount) => {
    if (paired.current) return;
    paired.current = true;
    // Des comptes Jellyfin d'avant ce jumelage (sans serveur Tentacle) : la TV n'y reviendra plus, leurs jetons meurent —
    // AVANT d'écrire la session : le moteur efface aussi celle qu'il tient.
    if (holdsDirectAccounts(storage)) await forgetDirectAccounts();
    resetDirectStreaming();
    jellyfinClient.setAccessToken(confirmed.token);
    setPreferencesToken(confirmed.token);
    storage.setItem("tentacle_token", confirmed.token);
    storage.setItem("tentacle_user", JSON.stringify({ Id: confirmed.user.id, Name: confirmed.user.name }));
    notifySessionChanged();
    setAccount(confirmed.user);
    setStep("success");
  }, [jellyfinClient, storage, resetDirectStreaming]);

  /** Code du relais confirmé : il apporte aussi l'adresse du serveur. */
  const relayConfirming = useRef(false);
  const onRelayConfirmed = useCallback(async (data: RelayStatusResponse) => {
    if (!data.serverUrl || !data.token || !data.user || relayConfirming.current) return;
    relayConfirming.current = true;
    // Sonde bornée : un serveur injoignable n'empêche pas le jumelage — le
    // réseau peut revenir — mais ne retient pas non plus le succès.
    const controller = new AbortController();
    const timeout = setTimeout(() => controller.abort(), HEALTH_TIMEOUT_MS);
    await fetch(`${data.serverUrl}/api/health`, { signal: controller.signal })
      // Une base en migration n'est pas une panne : l'écran d'attente le dira.
      .then((res) => res.json())
      .then(reportDatabaseState)
      .catch(() => undefined);
    clearTimeout(timeout);
    storage.setItem("tentacle_server_url", data.serverUrl);
    applyBackendUrl(data.serverUrl);
    jellyfinClient.setBaseUrl(`${data.serverUrl}/api/jellyfin`);
    await adopt({ token: data.token, user: data.user });
  }, [storage, jellyfinClient, adopt]);

  /** Serveur saisi à la main : vérifié, il devient le serveur de l'app. */
  const openServer = useCallback(async (address: string) => {
    if (!address.trim() || testing) return;
    setTesting(true);
    setServerError(null);
    try {
      const result = await verifyServer(address);
      if (result.success) {
        // Le serveur répond : une base en migration se dit par l'écran d'attente,
        // pas par une erreur de connexion à l'étape suivante.
        void checkServerDatabase(result.url).catch(() => undefined);
        storage.setItem("tentacle_server_url", result.url);
        applyBackendUrl(result.url);
        jellyfinClient.setBaseUrl(`${result.url}/api/jellyfin`);
        setStep("manualLogin");
      } else {
        setServerError(toServerError(result.errorKey, result.errorParams));
      }
    } catch {
      setServerError(toServerError("serverNotFoundRetry"));
    } finally {
      setTesting(false);
    }
  }, [testing, storage, jellyfinClient]);
  const submitServer = useCallback(() => void openServer(serverUrl), [openServer, serverUrl]);

  const changeUrl = useCallback((next: string) => {
    setServerUrl(next);
    setServerError(null);
  }, []);

  /** Un code → la saisie du serveur : celui dont on lisait le code n'est plus retenu, mais son adresse reste écrite. */
  const manualSetup = useCallback(() => {
    if (step === "manualCode") storage.removeItem("tentacle_server_url");
    setStep("manualServer");
  }, [step, storage]);

  /** Identifiant et mot de passe : la connexion jumelle comme un code. */
  const login = usePasswordLogin(adopt);
  const { leave: leaveLogin } = login;
  /** Identifiants → le code du serveur, en recours. */
  const showServerCode = useCallback(() => {
    leaveLogin();
    setStep("manualCode");
  }, [leaveLogin]);
  /** Identifiants → la saisie du serveur, qui reste retenu jusqu'à un autre. */
  const backToServer = useCallback(() => {
    leaveLogin();
    setStep("manualServer");
  }, [leaveLogin]);
  /** Code du serveur → les identifiants. */
  const backToLogin = useCallback(() => setStep("manualLogin"), []);

  /** La saisie du serveur → le QR code du relais, premier écran. */
  const backToCode = useCallback(() => {
    setServerError(null);
    setStep("relayCode");
  }, []);

  return {
    step,
    account,
    language,
    serverUrl,
    testing,
    serverError,
    changeLanguage,
    manualSetup,
    backToCode,
    changeUrl,
    submitServer,
    openServer,
    login,
    showServerCode,
    backToServer,
    backToLogin,
    onRelayConfirmed,
    onServerConfirmed: adopt,
    enter,
  };
}

export type PairingFlow = ReturnType<typeof usePairingFlow>;
