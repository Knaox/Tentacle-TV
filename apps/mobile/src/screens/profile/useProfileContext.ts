import { useMemo } from "react";
import { useServerCapabilities } from "@tentacle-tv/api-client";
import { useStoredUser } from "@/auth/useStoredUser";
import { useOfflineVisibility } from "@/hooks/offline/useOfflineVisibility";
import { useConnectivity } from "@/offline/useConnectivity";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { useThemeMode } from "@/theme";
import { engineOptionsFor } from "@/components/settings/controls/EngineOptionsRows";
import { useCanSwitchProfileFlag, useFamilyEntryShown, useIsProfileSession } from "./familyEntryHooks";
import { useLiveTransfersSetting } from "./offlineEntryHooks";
import { useBootSettings } from "./bootEntryHooks";
import { useSessionAbilities } from "./abilityEntryHooks";
import { playerSettingsContext } from "./playerSettingsContext";
import type { SettingsCatalogContext } from "@tentacle-tv/shared";
import { useFamilyAvailability } from "@/family/useFamilyAvailability";
import { useMobileLaunchAsked } from "@/family/profiles/useMobileLaunchAsked";

/** Le contexte qui décide de ce que la structure du profil montre (`profileStructure.ts`). */
export function useProfileContext(): SettingsCatalogContext {
  const offline = useOfflineMode();
  // Réactif : une relecture du profil (droits) re-rend la structure.
  const legacyIsAdmin = useStoredUser()?.Policy?.IsAdministrator === true;
  const { abilities, isAdmin } = useSessionAbilities(legacyIsAdmin);
  const { state: connectivity } = useConnectivity();
  const { visible: offlineVisible } = useOfflineVisibility();
  const { liquidGlass } = useThemeMode();
  const { available: familyOn } = useFamilyAvailability();
  const familyEntry = useFamilyEntryShown();
  const canSwitchProfile = useCanSwitchProfileFlag();
  const launchAsked = useMobileLaunchAsked();
  const profileSession = useIsProfileSession();
  const liveTransfers = useLiveTransfersSetting().available;
  const bootIntro = useBootSettings().available;
  const { capabilities } = useServerCapabilities();
  // La build et la plateforme ne changent pas pendant la vie de l'app.
  const player = useMemo(() => {
    const ctx = playerSettingsContext();
    return { advancedEngine: ctx.advancedEngine, engineOptions: engineOptionsFor(ctx).length > 0 };
  }, []);
  return useMemo(() => ({
    platform: "mobile",
    capabilities,
    abilities,
    offline,
    isAdmin,
    offlineVisible,
    // « Passer hors ligne » : seulement quand le serveur répond.
    canGoOffline: connectivity === "online" && offlineVisible,
    family: familyOn,
    familyEntry,
    canSwitchProfile,
    launchAsked,
    liquidGlass: liquidGlass.supported,
    advancedEngine: player.advancedEngine,
    engineOptions: player.engineOptions,
    bootIntro,
    liveTransfers,
    profileSession,
  }), [offline, isAdmin, abilities, connectivity, offlineVisible, familyOn, familyEntry, canSwitchProfile, launchAsked, liquidGlass.supported, capabilities, player, bootIntro, liveTransfers, profileSession]);
}
