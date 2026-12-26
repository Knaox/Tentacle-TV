import { useCallback } from "react";
import { useFunctionHere } from "@tentacle-tv/api-client";

/**
 * Les entrées des réglages qui ne vivent QUE sur le serveur Tentacle sans
 * passer par un droit du compte : les langues par bibliothèque et la mise en
 * page de l'accueil (préférences synchronisées). En session directe (un
 * Jellyfin seul), elles ne paraissent pas — ni ligne, ni volet vide.
 *
 * TRANSITION : ces deux documents ont encore la forme de la route du serveur
 * (`account.serverPreferences`) ; quand le cœur les rendra dans les deux modes,
 * ces entrées reviendront d'elles-mêmes.
 */
const PREFERENCE_ENTRIES: ReadonlySet<string> = new Set(["mediaLanguages", "personalization"]);

/** Rend le prédicat « cette entrée existe-t-elle ici ? ». */
export function useEntryHere(): (entryId: string) => boolean {
  const preferences = useFunctionHere("account.serverPreferences");
  return useCallback((entryId: string) => preferences || !PREFERENCE_ENTRIES.has(entryId), [preferences]);
}
