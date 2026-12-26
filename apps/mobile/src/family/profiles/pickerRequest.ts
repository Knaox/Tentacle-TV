import { useSyncExternalStore } from "react";

/**
 * « Qui regarde ? » EXIGÉ : la session d'un profil a pris fin (le serveur l'a coupée, le profil est
 * bloqué). Posé par le moteur (`session/engineSession.ts`) ou par le geste qui la ferme
 * (`switchSession.ts`), lu par la porte du lancement (`ProfileLaunchGate`).
 */

let request: string | null = null;
const listeners = new Set<() => void>();

function put(next: string | null): void {
  if (request === next) return;
  request = next;
  for (const listener of listeners) listener();
}

export function requestProfilePicker(reason: string): void {
  put(reason);
}

export function clearProfilePickerRequest(): void {
  put(null);
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function useProfilePickerRequest(): string | null {
  return useSyncExternalStore(subscribe, () => request, () => request);
}
