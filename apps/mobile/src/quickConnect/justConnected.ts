import { useEffect, useRef } from "react";

/**
 * Un appareil vient d'être validé, ou une TV jumelée : le serveur ne l'inscrit qu'au prochain relevé de CET appareil (deux
 * secondes pour un ordinateur, trois pour une TV). La liste relue tout de suite ne l'a donc pas encore.
 */
const REGISTERED_AFTER_MS = 4_500;
const listeners = new Set<() => void>();

export function noteConnected(): void {
  setTimeout(() => { for (const listener of [...listeners]) listener(); }, REGISTERED_AFTER_MS);
}

/** Relit une liste d'appareils une fois le nouveau inscrit. */
export function useNewcomers(reload: () => Promise<void>): void {
  const latest = useRef(reload);
  latest.current = reload;
  useEffect(() => {
    const listener = () => void latest.current();
    listeners.add(listener);
    return () => void listeners.delete(listener);
  }, []);
}
