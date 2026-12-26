import { useCallback, useEffect } from "react";
import { usePathname, useRouter } from "expo-router";
import { reportAccountAccess, useAccountAccess, useUserId } from "@tentacle-tv/api-client";
import { stopOfflineRuntime } from "@/offline/engineRuntime";
import { leaveServer, signOut } from "@/session/engineSession";
import { BootAwareOverlay } from "@/bootIntro/BootAwareModal";
import { useReportStartupOverlay } from "@/startup/useStartupOverlay";
import { accountAccessActions, isPlaybackRoute, type AccountAccessAction } from "./accountAccessModel";
import { AccountAccessScreen } from "./AccountAccessScreen";
import { useEndProfileSessionForAccess, useIsProfileSession } from "./profileSessionAdapter";

/**
 * La porte de l'accès du compte sur le mobile (docs/DROITS-UTILISATEURS.md
 * § 9.1, § 9.10) — la règle de tous les clients (`useAccountAccess`) : compte
 * DÉSACTIVÉ ou HORS DE SES HEURES (contrôle parental à horaires), la page
 * remplace l'application, au-dessus de tout, et le lecteur se ferme — une
 * lecture en cours est COUPÉE à l'heure limite et ne redémarre pas (le serveur
 * refuse aussi chaque flux, et garde la position par la clé d'administration).
 * Revenu dans ses heures, la page se lève seule. Monté une fois, à la racine.
 */
export function AccountAccessHost() {
  const userId = useUserId();
  const page = useAccountAccess({ enabled: userId !== null });
  const pathname = usePathname();
  const router = useRouter();
  const profileSession = useIsProfileSession();
  const endProfileSession = useEndProfileSessionForAccess();

  // La page remplace l'app : au démarrage, c'est elle le premier écran de l'ouverture.
  useReportStartupOverlay("access", page ? "active" : "quiet");

  useEffect(() => {
    if (page && isPlaybackRoute(pathname)) router.replace("/(tabs)");
  }, [page, pathname, router]);

  const run = useCallback((action: AccountAccessAction) => {
    // La page se lève : l'état bloqué n'appartient pas à la session qui vient.
    const leave = () => reportAccountAccess({ state: "allowed" });
    if (action === "switchProfile") {
      leave();
      endProfileSession();
      return;
    }
    if (action === "changeServer") {
      stopOfflineRuntime();
      void leaveServer().finally(leave);
      return;
    }
    void signOut().finally(leave);
  }, [endProfileSession]);

  if (!page) return null;
  return (
    // Le lecteur est une modale NATIVE sur iOS : la page passe par une `FullWindowOverlay` — née pendant
    // l'ouverture, dans l'écran du poulpe (`BootAwareOverlay`).
    <BootAwareOverlay bootOverlay="access">
      <AccountAccessScreen page={page} actions={accountAccessActions(profileSession)} onAction={run} />
    </BootAwareOverlay>
  );
}
