/** Le bouton de retour d'un écran : ce qu'il dit, et ce qu'il fait. Rien à refermer (lien profond) : l'accueil. */
import { useCallback, useContext } from "react";
import { NavigationContext } from "@react-navigation/native";
import { useRouter } from "expo-router";
import { useScreenHandle } from "./screenContext";

export function useScreenBack(): { canGoBack: boolean; back: () => void } {
  const handle = useScreenHandle();
  const navigation = useContext(NavigationContext);
  const router = useRouter();
  const canGoBack = handle !== null && !handle.root && (navigation?.canGoBack() ?? router.canGoBack());
  const back = useCallback(() => {
    if (canGoBack && handle) handle.back();
    else router.replace("/");
  }, [canGoBack, handle, router]);
  return { canGoBack, back };
}
