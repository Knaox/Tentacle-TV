/** Retirer des titres de l'appareil : un par un, le moteur efface les fichiers ; un seul avis à la fin. */
import { toast } from "@/kit/shell";
import { removeOfflineEntry } from "../engineApi";
import type { Say } from "../parts/words";

export async function removeTitles(files: readonly number[], t: Say): Promise<void> {
  let failed = 0;
  for (const file of files) await removeOfflineEntry("", file).catch(() => { failed += 1; });
  if (failed > 0) toast({ text: t("offline:removeFailed"), icon: "warning_circle-regular" });
  else toast({ text: t("offline:removed", { count: files.length }), icon: "trash-regular" });
}
