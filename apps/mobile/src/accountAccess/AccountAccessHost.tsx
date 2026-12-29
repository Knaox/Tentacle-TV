import { useCallback, useEffect } from "react";
import { usePathname, useRouter } from "expo-router";
import type { AccountAccessAction } from "@tentacle-tv/core/generated/AccountAccessAction";
import { stopOfflineRuntime } from "@/offline/engineRuntime";
import { leaveServer, signOut } from "@/session/engineSession";
import { BootAwareOverlay } from "@/bootIntro/BootAwareModal";
import { useReportStartupOverlay } from "@/startup/useStartupOverlay";
import { AccountAccessScreen } from "./AccountAccessScreen";
import { useAccountAccessPage } from "./accountAccessStore";
import { isPlaybackRoute } from "./playbackRoute";
import { useEndProfileSessionForAccess } from "./profileSessionAdapter";

/**
 * La porte de l'accès du compte sur le mobile (docs/DROITS-UTILISATEURS.md
 * § 9.1, § 9.10) : compte DÉSACTIVÉ ou HORS DE SES HEURES (contrôle parental à
 * horaires), la page remplace l'application, au-dessus de tout, et le lecteur se
 * ferme — une lecture en cours est COUPÉE à l'heure limite et ne redémarre pas
 * (le serveur refuse aussi chaque flux, et garde la position par la clé
 * d'administration). Revenu dans ses heures, la page se lève seule ; une session
 * qui change l'emporte aussi. Tout cela est au moteur (`accountAccessStore.ts`).
 * Monté une fois, à la racine.
 */
export function AccountAccessHost() {
  const page = useAccountAccessPage();
  const pathname = usePathname();
  const router = useRouter();
  const endProfileSession = useEndProfileSessionForAccess();

  // La page remplace l'app : au démarrage, c'est elle le premier écran de l'ouverture.
  useReportStartupOverlay("access", page ? "active" : "quiet");

  useEffect(() => {
    if (page && isPlaybackRoute(pathname)) router.replace("/(tabs)");
  }, [page, pathname, router]);

  const run = useCallback((action: AccountAccessAction) => {
    if (action === "switchProfile") return endProfileSession();
    if (action === "changeServer") {
      stopOfflineRuntime();
      return void leaveServer();
    }
    void signOut();
  }, [endProfileSession]);

  if (!page) return null;
  return (
    // Le lecteur est une modale NATIVE sur iOS : la page passe par une `FullWindowOverlay` — née pendant
    // l'ouverture, dans l'écran du poulpe (`BootAwareOverlay`).
    <BootAwareOverlay bootOverlay="access">
      <AccountAccessScreen page={page} onAction={run} />
    </BootAwareOverlay>
  );
}
