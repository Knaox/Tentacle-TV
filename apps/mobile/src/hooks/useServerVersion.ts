import Constants from "expo-constants";
import { useCoreQuery } from "@tentacle-tv/api-client";

/**
 * Version serveur minimale exigée par cette version de l'app : celle de
 * `versions.json → minServer`, la source unique, qu'`app.config.ts` pose dans
 * `extra.minServer` et qu'expo-constants embarque au build natif. Rien à
 * recopier à la main. Fallback très bas = jamais d'alerte si la valeur manque.
 */
export const MIN_SERVER_VERSION: string =
  (Constants.expoConfig?.extra?.minServer as string | undefined) ?? "0.0.0";

const VERSION = { domain: "session", type: "serverVersion" } as const;

/** La version du serveur Tentacle, lue par le moteur avec sa configuration ; `null` : aucun, ou il n'a pas encore répondu. */
export const useServerVersion = (): string | null => useCoreQuery(VERSION).data ?? null;
