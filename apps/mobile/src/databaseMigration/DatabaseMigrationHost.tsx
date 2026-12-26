import { useEffect } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { reconnectSocketNow } from "@tentacle-tv/api-client";
import { onMigrationEnded } from "@/offline/connectivityStore";
import { useConnectivity } from "@/offline/useConnectivity";
import { DatabaseMigrationScreen } from "./DatabaseMigrationScreen";
import { useReportStartupOverlay } from "@/startup/useStartupOverlay";
import { BootAwareOverlay } from "@/bootIntro/BootAwareModal";

/**
 * La SEULE porte de l'écran d'attente de la migration de la base sur le mobile, montée une fois à la racine. Le moteur
 * décide (`connectivity` : le serveur le dit, et il en déclare la capacité), relit l'avancement toutes les deux secondes
 * et annonce la fin : tout se relit alors, le compte et son jeton ne bougent pas.
 *
 * Sur iOS, le lecteur est au-dessus de la racine : l'écran passe par une `FullWindowOverlay`, posée seulement quand il
 * est là (le patron de `SessionMessageHost`). Sur Android, une vue après la pile suffit. Née pendant l'ouverture du
 * démarrage, elle vit dans l'écran du poulpe (`BootAwareOverlay`) : c'est elle le premier écran.
 */
export function DatabaseMigrationHost() {
  const { migration, migrationWords } = useConnectivity();
  const queryClient = useQueryClient();
  useEffect(() => onMigrationEnded(() => {
    void queryClient.invalidateQueries();
    reconnectSocketNow();
  }), [queryClient]);
  const shown = migration !== null && migrationWords !== null;
  useReportStartupOverlay("migration", shown ? "active" : "quiet");
  if (!shown) return null;
  return <BootAwareOverlay bootOverlay="migration"><DatabaseMigrationScreen view={migration} words={migrationWords} /></BootAwareOverlay>;
}
