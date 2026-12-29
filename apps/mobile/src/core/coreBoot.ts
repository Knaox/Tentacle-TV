/**
 * Le démarrage du moteur Rust dans l'app mobile : le module natif `TentacleCore`
 * (`@tentacle-tv/core-native`), remis à la porte commune (`provideCoreDoor`, api-client), puis la SESSION
 * que le moteur relit et tient (`session/engineSession.ts`).
 *
 * Lancé par `app/_layout.tsx` APRÈS le remplissage du stockage : la copie native des clés, que le moteur
 * lit sans passer par le JavaScript, est alors accordée (`storage/reconcile.ts`). Rien ne l'attend : la
 * session d'avant s'affiche de la mémoire, le moteur la confirme. Un moteur absent de ce binaire ou qui
 * ne démarre pas : l'app n'a pas d'autre chemin, un écran le dit (`EngineFailure.tsx`), et rien n'est effacé.
 *
 * L'app ne prête plus rien au moteur, sinon son identité : stockage, coffre et classement des textes sont
 * servis en natif (`TentacleHost`, core-native), JavaScript endormi ou non. Ce qu'il peut écrire :
 * `engineKeys.ts`.
 */
import { attachCoreData, provideCoreDoor, setCoreLanguage, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import { nativeCoreDoor } from "@tentacle-tv/core-native";
import { i18n } from "@tentacle-tv/shared";
import { queryClient } from "../providers/queryClient";
import { followEngineConnectivity, openConnectivity } from "../offline/connectivityStore";
import { followEngineDataSaver } from "../offline/dataSaverStore";
import { followEngineOffline, subscribeOfflineChanged } from "../offline/engineRuntime";
import { wasRefusedOffline } from "../offline/engine/refusedReads";
import { followEngineSession, openSession } from "../session/engineSession";
import type { RNStorageAdapter } from "../storage/RNStorageAdapter";
import { followAccountAccess } from "../accountAccess/accountAccessStore";
import { markCoreLaunched } from "./coreLaunch";
import { MOBILE_CLIENT_NAME, MOBILE_DEVICE_NAME, MOBILE_VERSION } from "./deviceIdentity";
import { bindEngineLooks } from "./engineLooks";
import { bindEngineStills } from "./engineStills";
import { followLiveLibrary } from "./liveWatch";

let booted = false;
/** Le moteur de ce binaire ; `undefined` : son module a levé au chargement. */
let door: ReturnType<typeof nativeCoreDoor> | undefined;

function boot(): void {
  door = nativeCoreDoor({ platform: "mobile", deviceName: MOBILE_DEVICE_NAME, clientName: MOBILE_CLIENT_NAME, appVersion: MOBILE_VERSION });
  void provideCoreDoor(door).then((started) => {
    // Une ligne au journal de l'appareil, en développement : `[coeur] démarré`.
    if (__DEV__) console.log(`[coeur] ${started ? "démarré" : door ? "en échec" : "absent de ce binaire"}`);
  });
  if (!door) return;
  followEngineSession(i18n.language);
  followEngineConnectivity();
  followEngineDataSaver();
  followEngineOffline();
  // La base s'est ouverte après coup : ce qu'un écran avait demandé trop tôt se redemande.
  subscribeOfflineChanged(() => void queryClient.refetchQueries({ predicate: wasRefusedOffline, type: "active" }));
  i18n.on("languageChanged", setCoreLanguage);
  // Ce qui est frais, ce qui est périmé, ce qui se montre dès l'ouverture : le tableau du moteur, appliqué au cache.
  attachCoreData(queryClient);
  bindEngineLooks();
  bindEngineStills();
  followLiveLibrary();
  followAccountAccess();
  // Le banc de la porte : jamais dans l'app livrée, l'adresse se pose à la construction (`coreBench.ts`).
  const benchSink = process.env.EXPO_PUBLIC_CORE_BENCH;
  if (benchSink) void import("./coreBench").then(({ runCoreBench }) => runCoreBench(benchSink));
}

/** « Réessayer » : ce que les écrans avaient demandé en vain se redemande s'il démarre. */
export async function restartCore(): Promise<void> {
  try {
    if (door === undefined) boot();
    else await provideCoreDoor(door);
    if (await whenCoreDoorSettled()) void queryClient.invalidateQueries();
  } catch {
    // Le même refus qu'au lancement : l'écran reste.
  }
}

/** Démarre le moteur une fois par chargement du JavaScript ; rend la main aussitôt, ne lève jamais. */
export function bootCore(appStorage: RNStorageAdapter): void {
  if (booted) return;
  booted = true;
  // D'abord, et sans le moteur : l'app s'ouvre sur sa session même s'il ne démarre pas.
  openSession(appStorage);
  openConnectivity(appStorage);
  try {
    boot();
  } catch (error) {
    // Le genre de l'erreur seulement : son message pourrait porter une adresse ou une valeur.
    console.warn(`[coeur] pas démarré (${error instanceof Error ? error.name : "inconnu"})`);
  } finally {
    markCoreLaunched();
  }
}
