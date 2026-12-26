import { useEffect, useRef } from "react";
import { AppState } from "react-native";
import { useQueryClient } from "@tanstack/react-query";
import { useJellyfinClient, useTentacleConfig } from "@tentacle-tv/api-client";
import { wifiOnlyAction } from "@tentacle-tv/offline-core";
import { refreshStoredUser } from "@/auth/refreshStoredUser";
import { useAccountUserId } from "@/family/profiles/profileSessionState";
import { useServerUrl } from "@/providers/ServerUrlContext";
import { publicLog } from "../../modules/offline-storage/publicLog";
import { syncAvatarCache } from "./avatarCache";
import { setTransfersSuspended } from "./backgroundParallel";
import { tellOffline } from "./engine/askOffline";
import { engineStatus } from "./engine/mirror";
import { pushEngineLimits } from "./engineRuntime";
import { syncPlayback } from "./engineApi";
import { useOfflinePushWake } from "./offlinePushWake";
import { runOnlineCascade } from "./onlineCascade";
import { configureDeviceSettings, setCellularAck, useCellularAck } from "./deviceSettings";
import { configureMusicOffline } from "@/octave/offline/keptMusic";
import { configureEngineSettings } from "@/player/engine/engineSettings";
import { isLocalPlaybackActive } from "./nowPlaying";
import { useOfflineDevHook } from "./offlineDevHook";
import { maybeRefreshOfflineCaches, refreshOfflineCaches } from "./prefsCache";
import { photographSession } from "./sessionPhoto";
import { isBackgroundTransfers, useWifiOnly } from "./settings";
import { useConnectivity } from "./useConnectivity";
import { useStorageReady } from "@/providers/StorageReadyContext";
import { useOfflineProfileSession } from "./rights/useOfflineOwner";

/** Au premier plan, le profil (photo, nom, droits) se relit au plus une fois par minute. */
const PROFILE_FOREGROUND_MIN_INTERVAL_MS = 60_000;

/**
 * Dit au moteur hors ligne ce que lui ne voit pas de la vie de l'application. Ne rend rien.
 *
 * - Chaque passage en ligne : la photo de session est repoussée, l'état de visionnage se
 *   resynchronise dans les deux sens, puis le hors ligne se prépare (fiches, pochettes) — avant
 *   toute autre requête du retour en ligne. Le moteur, lui, suit la session tout seul : il
 *   démarre, change de compte et prend un jeton renouvelé sans qu'on le lui dise.
 * - Un RETOUR en ligne (pas le premier démarrage) déclenche, après la
 *   resynchronisation, la cascade de rafraîchissement de l'accueil.
 * - L'app derrière, ou de retour : combien de transferts ensemble, comment une coupure se
 *   relance, et ce qui attendait repart (iOS gèle les minuteurs en arrière-plan).
 * - Le profil (photo, nom, droits) se relit à chaque passage en ligne et, au
 *   plus une fois par minute, au retour au premier plan ; la copie locale de
 *   la photo suit son étiquette.
 * - « Wi-Fi seulement » : les données mobiles mettent tout en pause système
 *   (sauf « continuer en données mobiles »), le Wi-Fi relance.
 *
 * Le hors ligne appartient au COMPTE de l'appareil : un lot lancé par lui continue en coulisse
 * pendant la session d'un profil. Ce qui photographie ou synchronise la session (photo, état de
 * visionnage, caches de langues) attend la session du compte : un profil n'y écrit rien.
 */
export function OfflineRuntimeSync() {
  const { serverUrl } = useServerUrl();
  const { storage } = useTentacleConfig();
  const profileSession = useOfflineProfileSession();
  const userId = useAccountUserId();
  const client = useJellyfinClient();
  // Développement : le hors ligne pilotable depuis l'inspecteur (voir le crochet).
  useOfflineDevHook(client, userId);
  // L'iPhone réveillé par le serveur quand une préparation s'achève sans lui.
  useOfflinePushWake();
  const { state, networkType, reachable } = useConnectivity();
  const wifiOnly = useWifiOnly();
  const cellularAck = useCellularAck();
  const online = state === "online";
  const token = profileSession ? null : storage.getItem("tentacle_token");
  const queryClient = useQueryClient();
  // L'état précédent : la cascade ne vaut que pour un retour, pas un démarrage.
  const wasOfflineRef = useRef(false);
  useEffect(() => {
    if (state === "offline-auto" || state === "offline-manual") wasOfflineRef.current = true;
  }, [state]);

  // Après l'hydratation seulement (voir StorageReadyContext).
  const storageReady = useStorageReady();
  useEffect(() => {
    if (!storageReady) return;
    configureDeviceSettings(storage);
    // Octave : la musique gardée sait qui est le compte de l'appareil (rien n'est lu ici).
    configureMusicOffline(storage);
    // Les réglages d'appareil du lecteur (moteur vidéo…) : même stockage, même moment.
    configureEngineSettings(storage);
  }, [storage, storageReady]);

  useEffect(() => {
    if (!online || !serverUrl || !token || !userId) return;
    photographSession(storage);
    // Le profil se relit à chaque passage en ligne, ouverture comprise : une
    // photo changée, ajoutée ou retirée ailleurs n'attend plus la prochaine
    // connexion. La copie locale suit, sur l'étiquette relue.
    void refreshStoredUser().finally(() => syncAvatarCache(userId, serverUrl, token, storage));
    // L'état de visionnage d'abord, puis les caches de langues et le seuil « vu » — la
    // lecture locale n'interroge jamais le serveur, même en ligne.
    const returning = wasOfflineRef.current;
    wasOfflineRef.current = false;
    void syncPlayback("all", true).then(() => {
      if (returning) runOnlineCascade(queryClient);
      tellOffline({ domain: "offline", type: "prepareOffline" });
      return refreshOfflineCaches(serverUrl, token, userId, storage);
    });
    // Un jeton rafraîchi ne relance pas tout le tour : le moteur le suit de lui-même.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [online, serverUrl, userId, profileSession]);

  useEffect(() => {
    const subscription = AppState.addEventListener("change", (status) => {
      if (status === "background") {
        // « Continuer en arrière-plan » désactivé : les transferts ne tournent
        // qu'à l'écran — pause système, relevée au retour au premier plan.
        if (!isBackgroundTransfers()) {
          tellOffline({ domain: "offline", type: "suspendForSystem" });
          return;
        }
        // Activé, sur iOS : le JavaScript va être suspendu et ne lancera plus
        // rien. On remet au système tout ce qu'on peut MAINTENANT — il mènera
        // ces transferts à leur terme sans nous. Sans ça, la file s'arrêtait
        // au premier épisode achevé.
        setTransfersSuspended(true);
        pushEngineLimits();
        const pending = engineStatus()?.pending ?? 0;
        if (pending > 0) publicLog("hors-ligne-fond", `app derrière : ${pending} transfert(s) en cours ou en file`);
        return;
      }
      if (status !== "active") return;
      setTransfersSuspended(false);
      pushEngineLimits();
      tellOffline({ domain: "offline", type: "resumeSystemPauses" });
      // Le système gèle les minuteurs en arrière-plan : les relances et les
      // suppressions dont l'échéance est passée pendant ce temps se rattrapent ici.
      tellOffline({ domain: "offline", type: "sweepRetries" });
      // Retour au premier plan en ligne : l'état de visionnage repart dans les
      // deux sens (au plus une fois par minute) — jamais pendant une lecture.
      if (online && serverUrl && token && userId && !isLocalPlaybackActive()) {
        void syncPlayback("all");
        void maybeRefreshOfflineCaches(serverUrl, token, userId, storage);
        // Une photo changée ailleurs pendant l'absence : l'app revenue au
        // premier plan la montre, et la copie locale ne se refait que si
        // l'étiquette a bougé.
        void refreshStoredUser({ minIntervalMs: PROFILE_FOREGROUND_MIN_INTERVAL_MS }).then((photoChanged) => {
          if (photoChanged) syncAvatarCache(userId, serverUrl, token, storage);
        });
      }
    });
    return () => subscription.remove();
  }, [storage, online, token, serverUrl, userId]);

  // Wi-Fi seulement : pause système en données mobiles — sauf accusé
  // « continuer en données mobiles », qui tombe au retour du Wi-Fi —, reprise
  // au retour du Wi-Fi.
  useEffect(() => {
    if (networkType === "wifi") setCellularAck(false);
    pushEngineLimits();
    // Wi-Fi reconnu avant la première sonde : ce qui attendait repart aussi
    // (`wifiOnlyAction`, recette Android D3) ; le moteur remet de côté ce
    // qu'il ne peut pas lancer.
    const action = wifiOnlyAction({ wifiOnly, networkType, cellularAck, reachable });
    if (action === "suspend") tellOffline({ domain: "offline", type: "suspendForSystem" });
    else if (action === "resume") tellOffline({ domain: "offline", type: "resumeSystemPauses" });
  }, [wifiOnly, cellularAck, networkType, reachable, online]);

  return null;
}
