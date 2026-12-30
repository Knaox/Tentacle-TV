import { useCallback, useEffect, useRef, useState } from "react";

/** Le temps de lire un mot. */
const TOAST_MS = 2400;

/** Ce que le dernier geste a fait, montré un instant ; le suivant prend sa place. */
export function useSheetToast(): { toast: string | null; say: (text: string) => void } {
  const [toast, setToast] = useState<string | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const say = useCallback((text: string) => {
    clearTimeout(timer.current);
    setToast(text);
    timer.current = setTimeout(() => setToast(null), TOAST_MS);
  }, []);
  useEffect(() => () => clearTimeout(timer.current), []);
  return { toast, say };
}
