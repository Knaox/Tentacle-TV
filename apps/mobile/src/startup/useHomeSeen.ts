import { useCallback, useEffect, useRef, useState } from "react";
import { usePathname } from "expo-router";
import { useIsFetching } from "@tanstack/react-query";
import { useCalm } from "./useCalm";

/** Le temps passé devant un accueil PRÊT (ses rangées sont là), en millisecondes. */
export function useHomeSeen(): { onHome: boolean; seenMs: () => number } {
  const pathname = usePathname();
  const calm = useCalm();
  const onHome = calm && pathname === "/";
  const loading = useIsFetching() > 0;
  const [ready, setReady] = useState(false);
  const since = useRef<number | null>(null);
  useEffect(() => { if (onHome && !loading) setReady(true); }, [onHome, loading]);
  // Quitté puis retrouvé, l'accueil se regarde de nouveau depuis le début.
  useEffect(() => { since.current = onHome && ready ? Date.now() : null; }, [onHome, ready]);
  const seenMs = useCallback(() => (since.current === null ? 0 : Date.now() - since.current), []);
  return { onHome: onHome && ready, seenMs };
}
