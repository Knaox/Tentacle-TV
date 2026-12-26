/**
 * Les titres transférés AVANT que la finalisation sache poser `hvc1`.
 *
 * En copiant du HEVC dans un MP4, ffmpeg nomme l'entrée d'échantillon `hev1` ;
 * AVFoundation n'ouvre le HEVC que sous `hvc1`. Les fichiers déjà sur
 * l'appareil se lisent donc avec le son et sans l'image, et les reprendre
 * coûterait des centaines de mégaoctets pour quatre octets. Une passe au
 * démarrage suffit, et elle n'a besoin d'aucun réseau : tout se joue sur le disque.
 *
 * Une seule fois dans la vie de l'installation : les transferts suivants
 * sortent déjà promus de la finalisation.
 */

import { canPromoteHevcTag, promoteHevcTag } from "../../modules/offline-storage";
import { resourceUri } from "./engine/deviceFiles";
import { engineStatus, entriesOf, settingOf, writeSetting } from "./engine/mirror";

/** Clé de stockage : elle vit en base, elle ne se renomme pas. */
const DONE_KEY = "hevc_tag_repair";

/** Balaie les titres déjà là, en tâche de fond, jamais attendue. */
export function runHevcRepair(): void {
  // Sans module (Expo Go, build antérieur), la passe n'aurait rien fait :
  // ne pas la marquer faite, pour qu'un build complet la rejoue.
  const account = engineStatus()?.account;
  if (!canPromoteHevcTag() || !account || settingOf(DONE_KEY) !== null) return;
  void promoteAll(account)
    .then(() => writeSetting(DONE_KEY, "1"))
    .catch(() => {
      // Best-effort : elle repassera au prochain démarrage.
    });
}

async function promoteAll(account: string): Promise<void> {
  for (const entry of entriesOf(account)) {
    // Seul l'Allégé passe par un conteneur MP4 fabriqué par Jellyfin ; l'Original
    // est le fichier du serveur, tel quel.
    if (entry.status !== "complete" || entry.variant !== "light" || !entry.relPath.endsWith(".mp4")) continue;
    await promoteHevcTag(resourceUri(entry.relPath));
  }
}
