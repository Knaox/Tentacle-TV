import { useEffect, useRef, useState } from "react";
import { useCalm } from "@/kit/motion";

/** Le fondu des commandes, au même pas ; mpv redessine ses sous-titres à chaque marche, une image sur deux lui suffit. */
const GLIDE_MS = 220;
const STEP_MS = 32;

/** Un nombre entier qui GLISSE vers sa nouvelle valeur au lieu d'y sauter. Mouvements réduits : il y va d'un coup. */
export function useGlide(target: number): number {
  const calm = useCalm();
  const [value, setValue] = useState(target);
  const now = useRef(target);
  useEffect(() => {
    const from = now.current;
    const put = (next: number) => { now.current = next; setValue(next); };
    if (from === target) return;
    if (calm) return put(target);
    const began = Date.now();
    const timer = setInterval(() => {
      const done = Math.min(1, (Date.now() - began) / GLIDE_MS);
      put(done === 1 ? target : Math.round(from + (target - from) * (1 - (1 - done) ** 3)));
      if (done === 1) clearInterval(timer);
    }, STEP_MS);
    return () => clearInterval(timer);
  }, [target, calm]);
  return value;
}
