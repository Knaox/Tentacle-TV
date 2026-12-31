import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { loginDirect } from "@tentacle-tv/api-client";
import type { ConnectWords } from "@tentacle-tv/core/generated/ConnectWords";
import { dropUnwantedAccount } from "../../auth/directAccounts";
import type { JellyfinToJoin } from "../../auth/directLaunch";
import { askEngine } from "../../core/askEngine";
import type { LoginError, PairingStep, ServerError } from "../../redesign/screens/pairing/pairingTypes";
import { useJellyfinCode } from "./useJellyfinCode";

/**
 * La connexion DIRECTE à un Jellyfin, sur les deux téléviseurs : une adresse, puis le code Quick Connect à approuver
 * depuis une app déjà connectée, avec le nom et le mot de passe à côté. Mêmes étapes, mêmes clés de focus et mêmes
 * sorties que pour un serveur Tentacle : seule change la réponse à « à qui parle-t-on ».
 *
 * Tout ce qui décide est au moteur : ce qu'est l'adresse, la version acceptée, la PHRASE de chaque refus
 * (`connect/identify`, `connect/failureWords`), l'ouverture de la session. Ici, l'enchaînement.
 */

/** Deux protocoles essayés de front, chacun borné : plus long que le délai ordinaire de la porte. */
const IDENTIFY_TIMEOUT_MS = 60_000;

export interface DirectFlowOptions {
  /** La connexion s'ouvre droit sur ce serveur. */
  target: JellyfinToJoin | null;
  /** La session est ouverte, et le compte retenu par l'appareil. */
  onConnected: () => void;
  /** L'adresse est celle d'un serveur Tentacle : le chemin de toujours. */
  onTentacle: (url: string) => void;
}

export function useDirectFlow({ target, onConnected, onTentacle }: DirectFlowOptions) {
  const { t } = useTranslation(["auth", "pairing", "errors"]);
  const [checking, setChecking] = useState(false);
  const [serverError, setServerError] = useState<ServerError | null>(null);
  const [jellyfin, setJellyfin] = useState<JellyfinToJoin | null>(target);
  const [username, setUsername] = useState(target?.username ?? "");
  const [password, setPassword] = useState("");
  const [signingIn, setSigningIn] = useState(false);
  const [error, setError] = useState<LoginError | null>(null);

  /** Ce qui part à chaque sortie : une réponse en retard ne ressort rien. */
  const turn = useRef(0);
  useEffect(() => () => { turn.current += 1; }, []);

  const say = useCallback((lines: readonly ConnectWords[]) => lines.map(({ key, values }) => t(key, values)).filter(Boolean).join(" "), [t]);
  /** La phrase d'un refus, choisie par le moteur ; sans lui, rien n'a pu partir. */
  const wordsOf = useCallback(async (code: string): Promise<string> => {
    const said = await askEngine({ domain: "connect", type: "failureWords", failure: { code }, place: "jellyfin" });
    return (said.ok && say(said.data.lines)) || t("auth:cannotReachServer");
  }, [say, t]);

  const connected = useCallback(async (server: JellyfinToJoin) => {
    turn.current += 1;
    // L'appareil retient ce compte, et ce que ce serveur a dit de lui : « Qui regarde ? » le montrera.
    await askEngine({ domain: "accounts", type: "directRemember", serverName: server.name, serverVersion: server.version });
    onConnected();
  }, [onConnected]);

  // Pendant qu'un mot de passe se vérifie, le code attend : deux sessions ne s'ouvrent pas à la fois.
  const code = useJellyfinCode(jellyfin && !signingIn ? jellyfin.serverUrl : null, () => { if (jellyfin) void connected(jellyfin); });

  const submitServer = useCallback(async (typed: string) => {
    const address = typed.trim();
    if (!address || checking) return;
    setChecking(true);
    setServerError(null);
    const mine = turn.current;
    const found = await askEngine({ domain: "connect", type: "identify", address }, IDENTIFY_TIMEOUT_MS);
    if (turn.current !== mine) return;
    setChecking(false);
    if (!found.ok) return setServerError({ message: found.code === "invalid_url" ? t("auth:invalidUrl") : await wordsOf(found.code) });
    const { kind, url, jellyfin: server, words } = found.data;
    if (server) return setJellyfin({ serverUrl: server.url, name: server.name, version: server.version });
    if (kind === "tentacle" && url) return onTentacle(url);
    setServerError({ message: say(words) || t("auth:cannotReachServer") });
  }, [checking, onTentacle, say, wordsOf, t]);

  const submitLogin = useCallback(async () => {
    const name = username.trim();
    if (!jellyfin || !name || signingIn) return;
    const secret = password;
    // Le mot de passe quitte l'état dès l'envoi : ni rangé, ni journalisé.
    setPassword("");
    setError(null);
    setSigningIn(true);
    const mine = turn.current;
    const result = await loginDirect(jellyfin.serverUrl, name, secret);
    if (turn.current !== mine) {
      // On est parti pendant la vérification : la session que le moteur vient d'ouvrir n'est à personne.
      if (result.ok) await dropUnwantedAccount(name === target?.username);
      return;
    }
    if (result.ok) return void connected(jellyfin);
    const message = await wordsOf(result.code);
    if (turn.current !== mine) return;
    setSigningIn(false);
    setError({ message });
  }, [jellyfin, username, password, signingIn, connected, wordsOf, target?.username]);

  /** Ce qu'on tapait et ce qu'on attendait s'oublient : l'étape se quitte. */
  const leave = useCallback(() => {
    turn.current += 1;
    setJellyfin(null);
    setChecking(false);
    setSigningIn(false);
    setServerError(null);
    setPassword("");
    setError(null);
  }, []);

  /** Ce que montre l'écran ; le premier écran et le succès restent à l'automate du jumelage. */
  const stepOn = (url: string): PairingStep => (jellyfin
    ? { kind: "manualLogin", serverUrl: jellyfin.name ?? jellyfin.serverUrl, username, password, signingIn, error, jellyfin: code }
    : { kind: "manualServer", url, checking, error: serverError });

  return {
    stepOn,
    signingInTo: jellyfin,
    typed: useCallback(() => setServerError(null), []),
    changeUsername: useCallback((next: string) => { setUsername(next); setError(null); }, []),
    changePassword: useCallback((next: string) => { setPassword(next); setError(null); }, []),
    submitServer,
    submitLogin,
    leave,
  };
}

export type DirectFlow = ReturnType<typeof useDirectFlow>;
