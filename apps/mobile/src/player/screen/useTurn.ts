import { useCallback, useContext, useEffect, useRef, useState } from "react";
import { Dimensions } from "react-native";
import { NavigationContext, type EventArg } from "@react-navigation/native";
import type { MotionStackOptions } from "@/kit/navigation";

/** Au-delà, l'écran ne se redressera pas : on n'attend plus. */
const UPRIGHT_MS = 700;

/** L'écran est debout, ou il ne le sera pas. */
function upright(): Promise<void> {
  const tall = () => { const { width, height } = Dimensions.get("window"); return height >= width; };
  if (tall()) return Promise.resolve();
  return new Promise((resolve) => {
    const done = () => { heard.remove(); clearTimeout(cap); resolve(); };
    const heard = Dimensions.addEventListener("change", () => { if (tall()) done(); });
    const cap = setTimeout(done, UPRIGHT_MS);
  });
}

export interface Turn {
  turned: boolean;
  turn: () => void;
  /** Rend l'écran debout si c'est « Tourner » qui l'a couché ; tenue quand il l'est. */
  straighten: () => Promise<void>;
}

/**
 * « Tourner » : couche l'image sans coucher le téléphone (rotation verrouillée, ou lu au lit). Le même bouton la redresse, et
 * quitter le lecteur aussi : la page part d'un écran déjà debout, et découvre un accueil qui l'est.
 *
 * L'orientation est celle de la PAGE, comme partout dans la pile (`routeMotion`). ⚠️ Pas `expo-screen-orientation` : libérer
 * l'écran y laissait l'accueil couché, et le redresser pouvait figer l'app pour de bon (son fil et le principal s'attendent).
 */
export function useTurn(): Turn {
  const [turned, setTurned] = useState(false);
  const laid = useRef(false);
  const navigation = useContext(NavigationContext);
  const put = useCallback((next: boolean) => { laid.current = next; setTurned(next); }, []);
  const hold = useCallback((orientation: MotionStackOptions["orientation"]) => navigation?.setOptions({ orientation }), [navigation]);

  const straighten = useCallback(async () => {
    if (!laid.current) return;
    put(false);
    hold("portrait_up");
    await upright();
  }, [put, hold]);
  const turn = useCallback(() => {
    if (!laid.current) {
      put(true);
      return hold("landscape");
    }
    // Redressée, la page suit de nouveau le téléphone — sauf recouchée entre-temps.
    void straighten().then(() => { if (!laid.current) hold("all"); });
  }, [put, hold, straighten]);

  // Tirée vers le bas, ou le Retour d'Android : la page part sans demander.
  useEffect(() => {
    const leaves = (event: EventArg<string, false, { closing?: boolean } | undefined>) => { if (event.data?.closing) void straighten(); };
    return navigation?.addListener("transitionStart" as never, leaves as never);
  }, [navigation, straighten]);
  return { turned, turn, straighten };
}
