/**
 * Le hors ligne du mobile appartient au COMPTE DE L'APPAREIL. Une session de PROFIL (membre ou invité) n'en voit rien ; le
 * compte, selon son droit et sa connexion. Le moteur le dit (`offline/runtime/surface.rs`) ; ici, son reflet.
 */
import { useSyncExternalStore } from "react";
import { useCoreFeature } from "@tentacle-tv/api-client";
import type { OfflineKeepRight } from "@tentacle-tv/core/generated/OfflineKeepRight";
import { useActiveProfile } from "@/family/profiles/profileSessionState";
import { offlineSurface } from "../engine/mirror";
import { subscribeOfflineChanged } from "../engineRuntime";

/** Garder un titre existe-t-il sur cette connexion ? Par un serveur Tentacle comme en direct chez Jellyfin. */
export const useKeepingHere = (): boolean => useCoreFeature("offline.keep");

/** Une session de profil est ouverte : le hors ligne n'existe pas pour elle. */
export const useOfflineProfileSession = (): boolean => useActiveProfile() !== null;

const keepRight = (): OfflineKeepRight => offlineSurface().keepRight;

/** Le droit de garder du compte de l'appareil, même pendant un profil. */
export const useAccountKeepRight = (): OfflineKeepRight => useSyncExternalStore(subscribeOfflineChanged, keepRight, keepRight);
