import { useEffect, useRef } from "react";
import { AppState } from "react-native";
import { useQueryClient } from "@tanstack/react-query";
import { refreshStoredUser } from "@/auth/refreshStoredUser";
import { useAccountUserId } from "@/family/profiles/profileSessionState";
import { useServerUrl } from "@/providers/ServerUrlContext";
import { syncAvatarCache } from "./avatarCache";
import { syncPlayback } from "./engineApi";
import { runOnlineCascade } from "./onlineCascade";
import { configureDeviceSettings } from "./deviceSettings";
import { configureMusicOffline } from "@/octave/offline/keptMusic";
import { configureEngineSettings } from "@/player/engine/engineSettings";
import { isLocalPlaybackActive } from "./nowPlaying";
import { useOfflineDevHook } from "./offlineDevHook";
import { syncTrackLanguages } from "./trackLanguages";
import { photographSession } from "./sessionPhoto";
import { useConnectivity } from "./useConnectivity";
import { useAppStorage } from "@/providers/AppStorageContext";
import { useStorageReady } from "@/providers/StorageReadyContext";
import { useAppSession } from "@/session/useAppSession";
import { useOfflineProfileSession } from "./rights/useOfflineOwner";

/** Au premier plan, le profil (photo, nom, droits) se relit au plus une fois par minute. */
const PROFILE_FOREGROUND_MIN_INTERVAL_MS = 60_000;
/** Les langues changées ailleurs, au plus toutes les cinq minutes. */
const LANGUAGES_FOREGROUND_MIN_INTERVAL_MS = 5 * 60_000;

/**
 * Ce qui suit la connexion et que le moteur ne porte pas encore. Ne rend rien.
 *
 * Le moteur fait seul le reste, sans aucun écran : ses transferts (réseau, « Wi-Fi seulement », app derrière), l'état
 * de visionnage dans les deux sens, les fiches et les pochettes des titres gardés, leurs droits
 * (`offline/runtime/device.rs`, `resync.rs`).
 *
 * - Chaque passage en ligne : la photo de session est repoussée ; le profil (photo, nom, droits) se relit, la copie
 *   locale de la photo suit ; les langues choisies aussi, dans les deux sens (le moteur les tient).
 * - Un RETOUR en ligne (pas le premier démarrage), une fois les lectures d'hors ligne remontées : la cascade de
 *   rafraîchissement de l'accueil.
 * - Au retour devant, les mêmes relectures, au plus une fois par minute.
 *
 * Ce qui photographie la session attend celle du COMPTE : un profil n'y écrit rien.
 */
export function OfflineRuntimeSync() {
  const { serverUrl } = useServerUrl();
  const storage = useAppStorage();
  const session = useAppSession();
  const profileSession = useOfflineProfileSession();
  const userId = useAccountUserId();
  // Développement : le hors ligne pilotable depuis l'inspecteur (voir le crochet).
  useOfflineDevHook(userId);
  const { state } = useConnectivity();
  const online = state === "online";
  const token = profileSession ? null : session.token;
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
    // L'état de visionnage d'abord, puis les langues : la lecture d'un titre gardé n'interroge jamais le serveur, même en ligne.
    const returning = wasOfflineRef.current;
    wasOfflineRef.current = false;
    // Le tour du moteur est déjà en vol : la question en attend la fin.
    void syncPlayback("all").then(() => {
      if (returning) runOnlineCascade(queryClient);
      return syncTrackLanguages();
    });
    // Un jeton rafraîchi ne relance pas tout le tour : le moteur le suit de lui-même.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [online, serverUrl, userId, profileSession]);

  useEffect(() => {
    const subscription = AppState.addEventListener("change", (status) => {
      if (status !== "active") return;
      if (online && serverUrl && token && userId && !isLocalPlaybackActive()) {
        void syncTrackLanguages(LANGUAGES_FOREGROUND_MIN_INTERVAL_MS);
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

  return null;
}
