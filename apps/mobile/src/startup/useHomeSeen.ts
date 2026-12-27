import { useCallback, useEffect, useRef, useState, useSyncExternalStore } from "react";
import { usePathname } from "expo-router";
import { useQueryClient } from "@tanstack/react-query";
import { useCalm } from "./useCalm";

const never = () => () => undefined;

/** Le temps passé devant un accueil PRÊT (ses rangées sont là), en millisecondes. */
export function useHomeSeen(): { onHome: boolean; seenMs: () => number } {
  const pathname = usePathname();
  const calm = useCalm();
  const onHome = calm && pathname === "/";
  const [ready, setReady] = useState(false);
  // Prêt une fois, l'accueil l'est pour de bon : suivre chaque demande de l'app redessinait pour rien ce qui attend ici.
  const client = useQueryClient();
  const watch = useCallback((tell: () => void) => client.getQueryCache().subscribe(tell), [client]);
  const loading = useSyncExternalStore(ready ? never : watch, () => client.isFetching() > 0);
  const since = useRef<number | null>(null);
  useEffect(() => { if (onHome && !loading) setReady(true); }, [onHome, loading]);
  // Quitté puis retrouvé, l'accueil se regarde de nouveau depuis le début.
  useEffect(() => { since.current = onHome && ready ? Date.now() : null; }, [onHome, ready]);
  const seenMs = useCallback(() => (since.current === null ? 0 : Date.now() - since.current), []);
  return { onHome: onHome && ready, seenMs };
}
