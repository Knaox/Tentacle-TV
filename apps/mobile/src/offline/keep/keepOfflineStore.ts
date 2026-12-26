/**
 * Demander « Garder hors ligne », de n'importe où : `openKeepOffline({ itemId })`. La feuille, montée une fois
 * (`KeepOfflineHost`), lit le titre au moteur et décide de ce qui se garde ici.
 */
import { useSyncExternalStore } from "react";
import type { OfflineKeepScope } from "@tentacle-tv/core/generated/OfflineKeepScope";

export interface KeepOfflineRequest {
  /** Un film, un épisode, une saison ou une série. */
  itemId: string;
  /** Ce qu'on veut garder d'abord ; absent : ce qui est désigné. */
  scope?: OfflineKeepScope;
}

/** Les appelants d'avant donnaient des titres entiers ; le premier suffit. Partira avec le dernier d'entre eux. */
interface LegacyRequest {
  mode: "single" | "season" | "series" | "selection";
  items: readonly { Id: string }[];
  seriesId?: string;
  title?: string;
}

let current: KeepOfflineRequest | null = null;
const listeners = new Set<() => void>();
const notify = (): void => listeners.forEach((listener) => listener());

function requestOf(asked: KeepOfflineRequest | LegacyRequest): KeepOfflineRequest | null {
  if ("itemId" in asked) return asked;
  const first = asked.items[0]?.Id;
  if (asked.mode === "series" && asked.seriesId) return { itemId: asked.seriesId };
  if (!first) return null;
  return { itemId: first, scope: asked.mode === "season" || asked.mode === "series" ? asked.mode : "title" };
}

export function openKeepOffline(asked: KeepOfflineRequest | LegacyRequest): void {
  current = requestOf(asked);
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
