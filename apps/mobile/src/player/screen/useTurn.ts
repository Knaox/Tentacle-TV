import { useCallback, useEffect, useRef, useState } from "react";
import * as ScreenOrientation from "expo-screen-orientation";

/**
 * « Tourner » : couche l'image sans coucher le téléphone (rotation verrouillée, ou lu au lit). Le même bouton la redresse, et
 * l'app reprend la main sur l'orientation en quittant le lecteur.
 */
export function useTurn(): { turned: boolean; turn: () => void } {
  const [turned, setTurned] = useState(false);
  const latest = useRef(turned);
  latest.current = turned;
  const turn = useCallback(() => {
    const next = !latest.current;
    setTurned(next);
    const { OrientationLock } = ScreenOrientation;
    ScreenOrientation.lockAsync(next ? OrientationLock.LANDSCAPE : OrientationLock.PORTRAIT_UP)
      // Redressée, elle suit de nouveau le téléphone.
      .then(() => (next ? undefined : ScreenOrientation.unlockAsync()))
      .catch(() => setTurned(!next));
  }, []);
  useEffect(() => () => { if (latest.current) void ScreenOrientation.unlockAsync().catch(() => undefined); }, []);
  return { turned, turn };
}
