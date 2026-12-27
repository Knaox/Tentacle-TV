import { useOfflineMode } from "@/offline/useOfflineMode";
import { useAppSession } from "@/session/useAppSession";
import { useFamilyPage } from "./useFamilyPage";

/** Ce serveur a-t-il une Famille ? Hors ligne, sans session ou sur un serveur d'avant : non, et rien ne s'en montre. */
export function useFamilyAvailability(): { available: boolean; settled: boolean } {
  const { mode } = useAppSession();
  const offline = useOfflineMode();
  const page = useFamilyPage();
  return { available: !offline && page.data != null, settled: offline || mode === null || page.status !== "loading" };
}
