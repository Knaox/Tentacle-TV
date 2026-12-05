/**
 * L'entrée « Connexion rapide » (valider un appareil) : la capacité `account.quickConnect`, ce que l'administration
 * laisse allumé (`features.quickConnect`) et une session personnelle — la règle est `quickConnectEntryShown`.
 * `profileSession` : l'app est ouverte au nom d'un profil de la Famille (chaque app le sait à sa façon).
 */

import { useAppConfig } from "../hooks/useConfig";
import { useServerCapability } from "../hooks/useServerCapabilities";
import { quickConnectEntryShown } from "./quickConnectApprove";

export function useQuickConnectEntry(profileSession: boolean): boolean {
  const capable = useServerCapability("account.quickConnect");
  const features = useAppConfig().data?.features.quickConnect;
  return quickConnectEntryShown({ capable, features, profileSession });
}
