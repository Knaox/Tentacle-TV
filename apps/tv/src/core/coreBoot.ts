import {
  CORE_SESSION_KEYS, directMarkWritten, provideCoreDoor, provideDirectMark, sessionKeyWritten, setCoreLanguage, startCoreSession,
} from "@tentacle-tv/api-client";
import { i18n } from "@tentacle-tv/shared";
import { tvStorage } from "../storage/RNStorageAdapter";
import { directMarkOf } from "./directSession";
import { ENGINE_ON_TV } from "./engineSwitch";
import { nativeTvDoor } from "./nativeDoor";

/**
 * Le démarrage du moteur Rust dans l'app TV : sa porte native, remise à la porte commune (`provideCoreDoor`, api-client).
 *
 * Lancé par `App.tsx` APRÈS le remplissage du stockage (sur Android TV, une lecture avant rend du vide : le moteur ne
 * retrouverait pas la session) et après les remises en ordre du lancement (déjumelage interrompu, profil quitté). Rien ne
 * l'attend : le premier écran ne dépend pas de lui. Éteint (`engineSwitch.ts`) ou absent de ce binaire : l'app marche par
 * le chemin d'avant.
 */
let booted = false;

/** Démarre le moteur une fois par chargement du JavaScript ; rend la main aussitôt. */
export function bootEngine(): void {
  if (booted || !ENGINE_ON_TV) return;
  booted = true;
  // La marque d'une session DIRECTE : avant que le moteur ait relu la session, rien ne part vers un serveur Tentacle.
  provideDirectMark(() => directMarkOf(tvStorage) !== null);
  tvStorage.onWrite((key) => {
    if (CORE_SESSION_KEYS.has(key)) directMarkWritten();
  });
  const door = nativeTvDoor();
  void provideCoreDoor(door).then((started) => {
    // Une ligne au journal de l'appareil, en développement : `[coeur] démarré`.
    if (__DEV__) console.log(`[coeur] ${started ? "démarré" : door ? "en échec" : "absent de ce binaire"}`);
  });
  if (!door) return;
  // La session laissée par le lancement précédent, puis celle que l'app écrira (jumelage, profil).
  void startCoreSession({ language: i18n.language });
  tvStorage.onWrite(sessionKeyWritten);
  i18n.on("languageChanged", setCoreLanguage);
}
