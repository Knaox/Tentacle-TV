import { useEffect, useState } from "react";
import { AppState } from "react-native";
import { usePathname, useSegments } from "expo-router";

/** Le calme exigé avant de paraître : une fenêtre qui se referme laisse la place. */
export const SETTLE_MS = 800;

function useAppActive(): boolean {
  const [active, setActive] = useState(AppState.currentState === "active");
  useEffect(() => {
    const subscription = AppState.addEventListener("change", (state) => setActive(state === "active"));
    return () => subscription.remove();
  }, []);
  return active;
}

/** Une fenêtre peut s'ouvrir ici : l'app est devant, ni lecteur, ni connexion, ni banc de développement. */
export function useCalm(): boolean {
  const pathname = usePathname();
  const [root] = useSegments();
  const active = useAppActive();
  return active && !pathname.startsWith("/watch") && root !== "watch" && root !== "(auth)" && root !== "dev";
}
