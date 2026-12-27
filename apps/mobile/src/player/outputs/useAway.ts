import { useEffect, useState } from "react";
import { AppState, Platform } from "react-native";
import type { PlayerSession } from "../session/playerSession";

/**
 * L'app passe derrière, ou revient. Sur Android la lecture s'y arrête et le JavaScript y dort : le moteur l'apprend, compte
 * lui-même la minute au bout de laquelle il rend la conversion, et tout se relit au retour. Rien à dire tant que l'image se
 * regarde encore ailleurs (`watched` : petite fenêtre, télé). Sur iOS le son continue derrière : ce n'est pas une absence.
 */
export function useAway(session: PlayerSession, watched: boolean): void {
  const [front, setFront] = useState(AppState.currentState !== "background");
  useEffect(() => {
    const listening = AppState.addEventListener("change", (state) => {
      setFront(state === "active");
      if (state === "active") void session.reread();
    });
    return () => listening.remove();
  }, [session]);
  const away = Platform.OS === "android" && !front && !watched;
  useEffect(() => {
    if (!away) return;
    session.gesture({ kind: "away", active: true });
    return () => session.gesture({ kind: "away", active: false });
  }, [away, session]);
}
