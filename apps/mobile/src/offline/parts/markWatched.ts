/** « Vu » d'un titre gardé : la base de l'appareil d'abord ; en ligne, le serveur l'apprend dans la foulée. */
import { isOfflineMode } from "../connectivityStore";
import { setLocalWatched, syncPlayback } from "../engineApi";

export function markWatched(itemIds: readonly string[], watched: boolean): void {
  void setLocalWatched([...itemIds], watched)
    .then(() => (isOfflineMode() ? undefined : syncPlayback("pending")))
    .catch(() => undefined);
}
