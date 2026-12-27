/**
 * Demander « Garder hors ligne », de n'importe où : `openKeepOffline({ itemId })`. La feuille, montée une fois
 * (`KeepOfflineHost`), lit le titre au moteur et décide de ce qui se garde ici.
 */
import { useSyncExternalStore } from "react";
import type { SkinFace } from "@/kit";
import type { OfflineKeepScope } from "@tentacle-tv/core/generated/OfflineKeepScope";

export interface KeepOfflineRequest {
  /** Un film, un épisode, une saison ou une série. */
  itemId: string;
  /** Ce qu'on veut garder d'abord ; absent : ce qui est désigné. */
  scope?: OfflineKeepScope;
  /** La peau de la fiche ou de la feuille qui l'ouvre ; absente : celle du thème. */
  skin?: SkinFace;
}

let current: KeepOfflineRequest | null = null;
const listeners = new Set<() => void>();
const notify = (): void => listeners.forEach((listener) => listener());

export function openKeepOffline(asked: KeepOfflineRequest): void {
  current = asked;
  notify();
}

export function closeKeepOffline(): void {
  if (current === null) return;
  current = null;
  notify();
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => void listeners.delete(listener);
}

export const useKeepOfflineRequest = (): KeepOfflineRequest | null => useSyncExternalStore(subscribe, () => current, () => current);
