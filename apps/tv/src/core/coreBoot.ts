import type { QueryClient } from "@tanstack/react-query";
import {
  attachCoreData, CORE_SESSION_KEYS, directMarkWritten, getCoreSession, provideCoreDoor, provideDirectMark, sessionKeyWritten, setCoreLanguage,
  startCoreSession, subscribeCoreSession,
} from "@tentacle-tv/api-client";
import { i18n } from "@tentacle-tv/shared";
import { directDeviceMode, engineKeysFor } from "@tentacle-tv/tv-core";
import { tvStorage } from "../storage/RNStorageAdapter";
import { nativeEngine, type NativeEngine } from "./nativeDoor";

/**
 * Le démarrage du moteur Rust dans l'app TV : sa porte native, remise à la porte commune (`provideCoreDoor`, api-client), et
 * la SESSION que l'app tient encore elle-même (jumelage, profils), relue par lui à chaque changement.
 *
 * Lancé par `App.tsx` APRÈS le remplissage du stockage et les remises en ordre du lancement (déjumelage interrompu, profil
 * quitté). Rien ne l'attend : le premier écran ne dépend pas de lui. Ce qui a besoin de lui passe par les crochets
 * d'api-client (`useCoreQuery`, `useCoreGesture`…), qui attendent sa réponse, et la bonne session.
 */
let booted = false;

/** Le moteur est-il lancé ? Avant, la porte commune dit « absent » alors qu'il n'a pas encore été appelé. */
export const isEngineLaunched = (): boolean => booted;

/** L'app et le moteur lisent les mêmes clés : chacun apprend ce que l'autre écrit. */
function shareKeys(engine: NativeEngine): void {
  engine.openKeys(engineKeysFor(tvStorage));
  tvStorage.onWrite((key, landed) => {
    if (!CORE_SESSION_KEYS.has(key)) return;
    engine.openKeys(engineKeysFor(tvStorage));
    sessionKeyWritten(key, landed.then(() => engine.keysSettled()));
  });
  // Ce qu'il écrit ne change rien à ce qu'il peut écrire : une connexion directe range le jeton AVANT sa marque, et refermer
  // entre les deux la couperait en plein milieu.
  engine.onKeyWritten((key, value) => tvStorage.engineWrote(key, value));
}

/** En développement, au journal de l'appareil : `[coeur] démarré`, puis la session qu'il tient, à chaque changement. */
const say = (what: string): void => { if (__DEV__) console.log(`[coeur] ${what}`); };

let engine: NativeEngine | null = null;

/** Remet une porte et la démarre ; la session suit. Vrai : le moteur est là. */
async function open(): Promise<boolean> {
  const started = provideCoreDoor(engine?.newDoor() ?? null).then((door) => {
    say(door ? "démarré" : engine ? "en échec" : "absent de ce binaire");
    return door !== null;
  });
  // La session laissée par le lancement précédent, puis celle que l'app écrira.
  if (engine) void startCoreSession({ language: i18n.language }, { questionsWait: true });
  return started;
}

/** Démarre le moteur une fois par chargement du JavaScript ; rend la main aussitôt, ne lève jamais. */
export function bootEngine(queryClient: QueryClient): void {
  if (booted) return;
  booted = true;
  // Une TV sans serveur Tentacle : rien ne part vers lui, ni avant que le moteur ait relu la session, ni pendant qu'on
  // choisit un compte (la page quittée reposait ses questions à une adresse vide).
  provideDirectMark(() => directDeviceMode(tvStorage) !== null);
  tvStorage.onAnyWrite((key) => {
    if (CORE_SESSION_KEYS.has(key)) directMarkWritten();
  });
  subscribeCoreSession(() => {
    const session = getCoreSession();
    say(session ? `session ${session.mode}, compte ${session.userId}` : "aucune session");
  });
  try {
    engine = nativeEngine();
    if (engine) shareKeys(engine);
    void open();
    i18n.on("languageChanged", setCoreLanguage);
    // Ce qui est frais, ce qui est périmé, ce qui se montre dès l'ouverture : le tableau du moteur, appliqué au cache.
    // (api-client est typé sur React Query v5, la TV est en v4 : le même objet, et `readOptions.ts` sait lequel.)
    attachCoreData(queryClient as unknown as Parameters<typeof attachCoreData>[0]);
  } catch (error) {
    // Le genre de l'erreur seulement : son message pourrait porter une adresse ou une valeur.
    console.warn(`[coeur] pas démarré (${error instanceof Error ? error.name : "inconnu"})`);
  }
}

/** Un nouvel essai, demandé par la page du moteur en panne (`EngineDownRedesign`). Vrai : il est là. */
export const restartEngine = (): Promise<boolean> => open().catch(() => false);
