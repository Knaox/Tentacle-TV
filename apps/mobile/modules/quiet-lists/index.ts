/**
 * LES LISTES SE TAISENT (iPhone, iPad) : React Native ne relit plus toutes les vues de toutes les listes à chaque image.
 * Tout se passe en natif, dès le lancement (`ios/QuietLists.swift`) ; ici, on vérifie en développement que ça tient.
 * Android n'a pas ce défaut, et n'a pas ce module.
 */
import { requireOptionalNativeModule } from "expo";

/** `quiet` : en place. `off` : l'interrupteur est coupé. `missing` : React Native a changé, l'app marche comme avant lui. */
type QuietLists = "quiet" | "off" | "missing";

const state = requireOptionalNativeModule<{ state: () => QuietLists }>("QuietLists")?.state() ?? null;

if (__DEV__ && state === "missing") {
  console.warn("[listes] React Native a changé : le parcours à taire n'est plus celui que l'on connaît (modules/quiet-lists/ios/QuietLists.swift).");
}
