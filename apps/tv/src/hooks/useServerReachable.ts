import { useState, useEffect, useCallback, useRef } from "react";
import { AppState } from "react-native";
import { useQueryClient } from "@tanstack/react-query";
import { reportDatabaseState } from "@tentacle-tv/api-client";
import type { ConnectivityReason } from "@tentacle-tv/shared";
import { probeDeviceNetwork } from "./deviceNetworkProbe";
import { publishServerReachability, registerServerProbe } from "./serverReachability";
import { useServerSilence } from "./useServerSilence";
import { abandonReads } from "../lib/serverAnswers";

/**
 * Détecte si le serveur Tentacle (ou le Jellyfin d'une session directe) est joignable, sans alarmer trop vite.
 *
 * Comportement :
 * - Au premier signal d'erreur (réseau ou 5xx d'une query), on sonde. Un échec
 *   ouvre une SÉRIE, que la sonde de confirmation, PERSISTENT_KO_MS (12 s) plus
 *   tard, conclut : encore un échec → "offline" ; un succès → série close. Ça
 *   absorbe un redémarrage backend de 5-15 s sans afficher de bannière.
 *   Sans cette conclusion, une série ouverte par un échec isolé le restait à
 *   vie : le prochain échec, des heures plus tard, basculait aussitôt
 *   "offline", sans les 12 s de grâce.
 * - Un serveur MUET (il accepte, ne répond jamais) ne fait aucune erreur : son
 *   silence, compté (`useServerSilence`), en tient lieu, et la série commence
 *   avec lui — une sonde muette elle aussi conclut aussitôt. Ses demandes
 *   pendues tiennent les connexions (six par serveur) : on les lâche avant de
 *   conclure, et avant chaque sonde hors ligne, sinon la sonde ferait la queue
 *   derrière elles et le retour du serveur ne se verrait jamais.
 * - Une fois marqué offline, ping toutes les 5 s pour détecter le retour rapide.
 * - Au retour : on invalide les queries actives pour rafraîchir, mais on ne
 *   touche JAMAIS à l'état d'auth (le token reste valide, pas de logout).
 * - Re-check au passage foreground.
 *
 * Cette stratégie protège la TV des redémarrages backend transitoires : si le
 * backend revient en moins de 12 s, l'utilisateur ne voit aucune bannière.
 *
 * La CAUSE d'un échec (`reason`, les cas partagés de `connectivityCase.ts`) :
 * une réponse en erreur accuse le serveur ; pas de réponse, on demande au
 * système s'il a un réseau (`deviceNetworkProbe`) — non : « Vous êtes hors
 * ligne » ; oui : le serveur, ou la connexion trop lente pour le joindre.
 */
const PROBE_TIMEOUT_MS = 4000;
const PERSISTENT_KO_MS = 12_000;
const POLL_OFFLINE_MS = 5_000;

/** Ce qui dit qu'un serveur Tentacle, ou un Jellyfin en direct, répond. */
export const TENTACLE_HEALTH_PATH = "/api/health";
export const JELLYFIN_HEALTH_PATH = "/System/Info/Public";

/** `healthPath` : la page sondée — celle d'un serveur Tentacle, sauf une session directe, dont le serveur est Jellyfin. */
export function useServerReachable(serverUrl: string | null, healthPath = TENTACLE_HEALTH_PATH) {
  const queryClient = useQueryClient();
  const [isReachable, setIsReachable] = useState(true);
  const [reason, setReason] = useState<ConnectivityReason>(null);
  const intervalRef = useRef<ReturnType<typeof setInterval> | null>(null);
  // Timestamp du premier échec consécutif. Reset dès qu'un check réussit.
  const firstKoAtRef = useRef<number | null>(null);
  // La sonde de confirmation de la série en cours (cf. en-tête).
  const confirmTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const wasOfflineRef = useRef(false);
  const clearConfirm = useCallback(() => {
    if (confirmTimerRef.current) { clearTimeout(confirmTimerRef.current); confirmTimerRef.current = null; }
  }, []);

  /** `null` : le serveur répond ; sinon, pourquoi pas. */
  const probeServer = useCallback(async (): Promise<ConnectivityReason> => {
    if (!serverUrl) return null;
    const controller = new AbortController();
    const timeout = setTimeout(() => controller.abort(), PROBE_TIMEOUT_MS);
    try {
      const res = await fetch(`${serverUrl}${healthPath}`, { signal: controller.signal });
      if (!res.ok) return "backend";
      if (healthPath !== TENTACLE_HEALTH_PATH) return null;
      // La base du serveur en migration : il RÉPOND — ce n'est pas une panne,
      // l'écran d'attente le dit (`MigrationRedesign`).
      reportDatabaseState(await res.json().catch(() => null));
      return null;
    } catch {
      if (!(await probeDeviceNetwork())) return "network";
      return controller.signal.aborted ? "timeout" : "backend";
    } finally {
      clearTimeout(timeout);
    }
  }, [serverUrl, healthPath]);

  /** Les lectures pendues, sauf les sondes : elles finissent seules. */
  const abandonHung = useCallback(() => {
    if (serverUrl) abandonReads((url) => url.startsWith(serverUrl) && url !== `${serverUrl}${healthPath}`);
  }, [serverUrl, healthPath]);

  // La sonde de confirmation rappelle la DERNIÈRE évaluation, pas celle de
  // l'échec qui l'a programmée (closure périmée sur `isReachable`).
  const evaluateRef = useRef<() => Promise<void>>(async () => {});

  const evaluate = useCallback(async (silentSince?: number) => {
    if (wasOfflineRef.current) abandonHung();
    let failure = await probeServer();
    if (failure !== null && silentSince !== undefined && !wasOfflineRef.current) {
      abandonHung();
      failure = await probeServer();
    }
    setReason(failure);
    if (failure === null) {
      clearConfirm();
      firstKoAtRef.current = null;
      if (!isReachable || wasOfflineRef.current) {
        // Le serveur vient de revenir : rafraîchit les données stale, sans
        // toucher à l'auth (cache reste, pas de logout). Une demande restée sans
        // réponse est abandonnée d'abord : sinon elle attend encore, et rien ne se redemande.
        await queryClient.cancelQueries();
        queryClient.invalidateQueries();
      }
      wasOfflineRef.current = false;
      setIsReachable(true);
      return;
    }
    // Échec : on note la 1ère erreur, on n'alarme qu'au-delà du seuil — et la
    // sonde de confirmation conclura la série, qu'une autre erreur survienne
    // ou non d'ici là.
    if (firstKoAtRef.current == null) {
      firstKoAtRef.current = silentSince ?? Date.now();
      clearConfirm();
      confirmTimerRef.current = setTimeout(() => {
        confirmTimerRef.current = null;
        void evaluateRef.current();
      }, PERSISTENT_KO_MS);
    }
    const elapsed = Date.now() - firstKoAtRef.current;
    if (elapsed >= PERSISTENT_KO_MS) {
      wasOfflineRef.current = true;
      setIsReachable(false);
    }
  }, [probeServer, abandonHung, queryClient, isReachable, clearConfirm]);
  evaluateRef.current = evaluate;
  useServerSilence(serverUrl, evaluate);

  // La promesse dit quand le test a répondu (« Nouvelle tentative… »).
  const retry = useCallback(() => evaluate(), [evaluate]);

  // Lisible hors de l'application : le lecteur la lit (cf. serverReachability).
  useEffect(() => { publishServerReachability(isReachable, reason); }, [isReachable, reason]);
  useEffect(() => {
    registerServerProbe(retry);
    return () => registerServerProbe(null);
  }, [retry]);

  // Plus d'URL serveur (déconnexion / changement de serveur) : on n'a plus rien
  // à sonder → on repasse "joignable" pour masquer immédiatement la bannière,
  // sinon l'overlay restait collé sur l'écran de jumelage après un logout.
  useEffect(() => {
    if (!serverUrl) {
      clearConfirm();
      firstKoAtRef.current = null;
      wasOfflineRef.current = false;
      setIsReachable(true);
      setReason(null);
    }
  }, [serverUrl, clearConfirm]);

  // Démontage : plus de sonde de confirmation orpheline.
  useEffect(() => clearConfirm, [clearConfirm]);

  // Ping rapide quand on est marqué offline pour détecter le retour vite
  useEffect(() => {
    if (!isReachable && serverUrl) {
      intervalRef.current = setInterval(() => { void evaluate(); }, POLL_OFFLINE_MS);
    }
    return () => {
      if (intervalRef.current) {
        clearInterval(intervalRef.current);
        intervalRef.current = null;
      }
    };
  }, [isReachable, serverUrl, evaluate]);

  // Re-check au retour foreground
  useEffect(() => {
    const sub = AppState.addEventListener("change", (state) => {
      if (state === "active") void evaluate();
    });
    return () => sub.remove();
  }, [evaluate]);

  // Écoute les erreurs réseau + HTTP 500+ de React Query : déclenche evaluate()
  // mais ne marque pas immédiatement offline (cf. seuil PERSISTENT_KO_MS).
  useEffect(() => {
    const cache = queryClient.getQueryCache();
    const unsubscribe = cache.subscribe((event) => {
      if (event.type === "updated" && event.action?.type === "error") {
        const error = event.action.error;
        const isNetworkError = error instanceof TypeError && error.message === "Network request failed";
        const isServerError = (error as { status?: number })?.status !== undefined && (error as { status: number }).status >= 500;
        if (isNetworkError || isServerError) {
          void evaluate();
        }
      }
    });
    return unsubscribe;
  }, [queryClient, evaluate]);

  return { isReachable, reason, retry };
}
