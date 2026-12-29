import { useSyncExternalStore } from "react";

/**
 * La bascule hors connexion d'une session de PROFIL vers le compte de
 * l'appareil (`OfflineAccountFallback`), dite une fois : le message de passage
 * hors ligne porte une ligne de plus — « Retour au compte de cet appareil » —
 * jusqu'à ce qu'il s'efface ou que le réseau revienne.
 */

/** Le nom du compte revenu ; `""` s'il est illisible ; null : rien à dire. */
let pending: string | null = null;
const listeners = new Set<() => void>();

function emit(): void {
  for (const listener of listeners) listener();
}

export function noteAccountFallback(accountName: string | null): void {
  pending = accountName ?? "";
  emit();
}

export function clearAccountFallbackNotice(): void {
  if (pending === null) return;
  pending = null;
  emit();
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** Le nom du compte à dire (`""` : sans nom), ou null. */
export function useAccountFallbackNotice(): string | null {
  return useSyncExternalStore(subscribe, () => pending, () => pending);
}
