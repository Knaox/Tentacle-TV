import { ConnectivityBinding } from "./ConnectivityBinding";
import { OfflineEventsBinding } from "./OfflineEventsBinding";
import { OfflineReadyNotifier } from "./OfflineReadyNotifier";
import { OfflineLiveActivity } from "./live/OfflineLiveActivity";
import { ExpiredGate } from "./away/ExpiredGate";
import { SwitchedNotice } from "./away/SwitchedNotice";
import { KeepOfflineHost } from "./keep/KeepOfflineHost";
import { OfflineRouteGuard } from "./OfflineRouteGuard";
import { OfflineRuntimeSync } from "./OfflineRuntimeSync";
import { OfflineRightsSync } from "./rights/OfflineRightsSync";
import { OfflineAccountFallback } from "./rights/OfflineAccountFallback";
import { useOfflineProfileSession } from "./rights/useOfflineOwner";
import { useAccountUserId } from "@/family/profiles/profileSessionState";

/**
 * Point de montage UNIQUE du hors ligne dans `app/_layout.tsx`, sous AppProviders : ce qui suit la connexion et le
 * moteur, la garde de route, la feuille « garder », l'avis de bascule. Une seule chose couvre l'écran : un compte que
 * trente jours sans serveur ne permettent plus de tenir pour valide.
 */
export function OfflineShell() {
  // Le hors ligne est au compte de l'appareil : son suivi en direct et ses annonces aussi, muets
  // pendant une session de profil (le lot du compte continue en coulisse).
  const ownerUserId = useAccountUserId();
  const hidden = useOfflineProfileSession();
  return (
    <>
      <ConnectivityBinding />
      <OfflineAccountFallback />
      <OfflineRuntimeSync />
      <OfflineRightsSync />
      <OfflineEventsBinding />
      <OfflineReadyNotifier ownerUserId={ownerUserId} hidden={hidden} />
      <OfflineLiveActivity ownerUserId={ownerUserId} hidden={hidden} />
      <KeepOfflineHost />
      <OfflineRouteGuard />
      <SwitchedNotice />
      <ExpiredGate />
    </>
  );
}
