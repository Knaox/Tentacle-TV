import { ConnectivityBinding } from "./ConnectivityBinding";
import { OfflineEventsBinding } from "./OfflineEventsBinding";
import { ExpiredGate } from "./away/ExpiredGate";
import { SwitchedNotice } from "./away/SwitchedNotice";
import { KeepOfflineHost } from "./keep/KeepOfflineHost";
import { OfflineRouteGuard } from "./OfflineRouteGuard";
import { OfflineRuntimeSync } from "./OfflineRuntimeSync";
import { OfflineRightsSync } from "./rights/OfflineRightsSync";
import { OfflineAccountFallback } from "./rights/OfflineAccountFallback";

/**
 * Point de montage UNIQUE du hors ligne dans `app/_layout.tsx`, sous AppProviders : ce qui suit la connexion et le
 * moteur, la garde de route, la feuille « garder », l'avis de bascule. Une seule chose couvre l'écran : un compte que
 * trente jours sans serveur ne permettent plus de tenir pour valide.
 */
export function OfflineShell() {
  return (
    <>
      <ConnectivityBinding />
      <OfflineAccountFallback />
      <OfflineRuntimeSync />
      <OfflineRightsSync />
      <OfflineEventsBinding />
      <KeepOfflineHost />
      <OfflineRouteGuard />
      <SwitchedNotice />
      <ExpiredGate />
    </>
  );
}
