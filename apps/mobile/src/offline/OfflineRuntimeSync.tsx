import { useEffect } from "react";
import { useAccountUserId } from "@/family/profiles/profileSessionState";
import { configureMusicOffline } from "@/octave/offline/keptMusic";
import { configureEngineSettings } from "@/player/engine/engineSettings";
import { useAppStorage } from "@/providers/AppStorageContext";
import { useStorageReady } from "@/providers/StorageReadyContext";
import { configureDeviceSettings } from "./deviceSettings";
import { useOfflineDevHook } from "./offlineDevHook";

/**
 * Les réglages d'appareil du hors ligne et du lecteur, lus une fois le stockage de l'application prêt (voir
 * `StorageReadyContext`). Ne rend rien.
 *
 * Tout ce qui suit la connexion est au moteur, sans aucun écran : les transferts, l'état de visionnage dans les deux
 * sens, le compte et sa photo, les langues choisies, les fiches et les pochettes des titres gardés, leurs droits
 * (`offline/runtime/returns.rs`).
 */
export function OfflineRuntimeSync() {
  const storage = useAppStorage();
  const storageReady = useStorageReady();
  // Développement : le hors ligne pilotable depuis l'inspecteur (voir le crochet).
  useOfflineDevHook(useAccountUserId());
  useEffect(() => {
    if (!storageReady) return;
    configureDeviceSettings(storage);
    // Octave : la musique gardée sait qui est le compte de l'appareil (rien n'est lu ici).
    configureMusicOffline(storage);
    // Les réglages d'appareil du lecteur (moteur vidéo…) : même stockage, même moment.
    configureEngineSettings(storage);
  }, [storage, storageReady]);
  return null;
}
