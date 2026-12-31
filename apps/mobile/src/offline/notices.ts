/** Ce que le moteur demande d'annoncer dans le centre du téléphone : quand et avec quels mots, il l'a décidé. */
import type { OfflineNotice } from "@tentacle-tv/core/generated/OfflineNotice";
import { publicLog } from "../../modules/offline-storage/publicLog";
import { presentLocalNotification } from "@/services/localNotifications";
import { ensureNotificationPermission } from "@/services/pushNotifications";

export function postOfflineNotice(notice: OfflineNotice): void {
  switch (notice.kind) {
    case "askPermission":
      return void ensureNotificationPermission();
    case "diskFull":
      return void presentLocalNotification(notice.title, notice.body, { type: "offline_disk_full" });
    case "ready":
      // Un seul titre : le toucher l'ouvre ; plusieurs : « Sur cet appareil ».
      return void presentLocalNotification(notice.title, notice.body, { type: "offline_ready", ...(notice.itemId === null ? {} : { itemId: notice.itemId }) })
        .then((posted) => publicLog("transferts", `« Prêt à regarder » ${posted ? "posée" : "refusée (permission ?)"}`));
  }
}
