import { useQuery } from "@tanstack/react-query";
import { useServerCapability } from "@tentacle-tv/api-client";
import { askOffline } from "../engine/askOffline";
import { useConnectivity } from "../useConnectivity";

/** Un droit qui change au serveur (`rights:changed`) rend cette requête périmée, comme le reste (`applyRightsChanged`). */
const OFFLINE_VERDICTS_KEY = "offline-verdicts";

/**
 * « Un droit a changé » passe d'ici au moteur, qui fait rejuger au serveur les titres gardés et retient le verdict,
 * même hors ligne. Les retours en ligne et les titres qui arrivent, il les juge seul. Ne rend rien.
 */
export function OfflineRightsSync() {
  const capable = useServerCapability("offline.verdicts");
  const online = useConnectivity().state === "online";
  useQuery({
    queryKey: [OFFLINE_VERDICTS_KEY],
    queryFn: () => askOffline({ domain: "offline", type: "refreshOfflineVerdicts" }),
    enabled: capable && online,
    staleTime: Infinity,
    retry: 1,
  });
  return null;
}
