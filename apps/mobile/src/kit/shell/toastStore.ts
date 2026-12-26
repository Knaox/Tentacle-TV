/** Un avis bref : un seul à la fois, le dernier gagne. `toast({ text, icon })`, de n'importe où. */
import { useSyncExternalStore } from "react";
import type { IconName } from "../icons/Icon";

export interface ToastSpec {
  text: string;
  icon?: IconName;
  /** Combien de temps il reste, en millisecondes. */
  duration?: number;
}

export interface LiveToast extends ToastSpec { id: number }

export const TOAST_MS = 1900;

let current: LiveToast | null = null;
let nextId = 1;
let timer: ReturnType<typeof setTimeout> | undefined;
const listeners = new Set<() => void>();

function show(next: LiveToast | null): void {
  current = next;
  listeners.forEach((notify) => notify());
}

export function toast(spec: ToastSpec): void {
  clearTimeout(timer);
  show({ ...spec, id: nextId++ });
  timer = setTimeout(() => show(null), spec.duration ?? TOAST_MS);
}

function subscribe(notify: () => void): () => void {
  listeners.add(notify);
  return () => { listeners.delete(notify); };
}

export function useToast(): LiveToast | null {
  return useSyncExternalStore(subscribe, () => current, () => current);
}
