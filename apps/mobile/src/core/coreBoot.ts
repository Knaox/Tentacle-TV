/**
 * Le démarrage du moteur Rust dans l'app mobile : le module natif `TentacleCore`
 * (`@tentacle-tv/core-native`), remis à la porte commune (`provideCoreDoor`, api-client).
 *
 * Lancé par `app/_layout.tsx` APRÈS le remplissage du stockage (avant, le moteur lirait du vide et ne
 * retrouverait pas la session). Rien ne l'attend et rien n'en dépend : aucun écran n'est branché sur
 * lui. Un moteur absent de ce binaire ou qui ne démarre pas laisse l'app telle qu'elle est.
 *
 * ⚠️ Le moteur démarre SANS SESSION : il ne lit aucune clé et n'envoie aucune requête tant que personne
 * ne s'en sert. Le premier écran branché appellera `startCoreSession()` (api-client) ; alors seulement
 * il relit la session, interroge le serveur et suit ce que l'app écrit.
 *
 * Ce que l'app prête au moteur : son stockage (les clés `tentacle_*`), que le JavaScript rend encore,
 * en lecture seule (`coreStorage.ts`), et l'identité qu'elle annonce à Jellyfin, donnée une fois. Le coffre et le classement des textes sont
 * servis en natif (`TentacleHost`, core-native) : le moteur les obtient même JavaScript endormi.
 */
import AsyncStorage from "@react-native-async-storage/async-storage";
import { configureCoreSession, coreHostStorage, provideCoreDoor, sessionKeyWritten, setCoreLanguage } from "@tentacle-tv/api-client";
import { nativeCoreDoor, nativeVault } from "@tentacle-tv/core-native";
import { i18n } from "@tentacle-tv/shared";
import type { RNStorageAdapter } from "../storage/RNStorageAdapter";
import { coreStorage } from "./coreStorage";
import { MOBILE_CLIENT_NAME, MOBILE_DEVICE_NAME, MOBILE_VERSION } from "./deviceIdentity";

let booted = false;

function boot(appStorage: RNStorageAdapter): void {
  const door = nativeCoreDoor({
    storage: coreHostStorage(coreStorage(appStorage, AsyncStorage)),
    vault: nativeVault() ?? undefined,
    device: { platform: "mobile", deviceName: MOBILE_DEVICE_NAME, clientName: MOBILE_CLIENT_NAME, appVersion: MOBILE_VERSION },
  });
  void provideCoreDoor(door).then((started) => {
    // Une ligne au journal de l'appareil, en développement : `[coeur] démarré`.
    if (__DEV__) console.log(`[coeur] ${started ? "démarré" : door ? "en échec" : "absent de ce binaire"}`);
  });
  if (!door) return;
  // De quoi ouvrir la session du moteur le jour où un écran la demande, au pas de celle de l'app.
  configureCoreSession({ language: i18n.language });
  appStorage.onWrite(sessionKeyWritten);
  i18n.on("languageChanged", setCoreLanguage);
  // Le banc de la porte : jamais dans l'app livrée, l'adresse se pose à la construction (`coreBench.ts`).
  const benchSink = process.env.EXPO_PUBLIC_CORE_BENCH;
  if (benchSink) void import("./coreBench").then(({ runCoreBench }) => runCoreBench(benchSink));
}

/** Démarre le moteur une fois par chargement du JavaScript ; rend la main aussitôt, ne lève jamais. */
export function bootCore(appStorage: RNStorageAdapter): void {
  if (booted) return;
  booted = true;
  try {
    boot(appStorage);
  } catch (error) {
    // Le genre de l'erreur seulement : son message pourrait porter une adresse ou une valeur.
    console.warn(`[coeur] pas démarré (${error instanceof Error ? error.name : "inconnu"})`);
  }
}
