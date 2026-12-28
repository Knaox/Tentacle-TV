/** Les feuilles montrées, dans l'ordre où elles se sont ouvertes : la coquille les pose au-dessus de tout. */
import { useSyncExternalStore, type ReactNode, type RefObject } from "react";
import type { View } from "react-native";

/**
 * `auto` : au pouce sur téléphone, une carte au centre sur tablette. `side` : un panneau au bord droit,
 * pendant un film (téléphone couché, tablette).
 */
export type SheetPlacement = "auto" | "side";

/** Un menu vit dans le même magasin : un seul ordre d'ouverture, un seul Retour. Il naît de cette vue et y retourne. */
export interface MenuAnchor { anchor: RefObject<View | null> }

export interface SheetSpec {
  id: number;
  visible: boolean;
  placement: SheetPlacement | MenuAnchor;
  /** L'habille de la peau de l'écran qui l'a ouverte. */
  skin: (node: ReactNode) => ReactNode;
  /** VoiceOver la nomme en arrivant. */
  label?: string;
  onClose: () => void;
  onClosed?: () => void;
  content: ReactNode;
}

let sheets: readonly SheetSpec[] = [];
const listeners = new Set<() => void>();
let nextId = 1;

function publish(next: readonly SheetSpec[]): void {
  sheets = next;
  listeners.forEach((notify) => notify());
}

export function claimSheetId(): number {
  return nextId++;
}

/** Montre ou met à jour une feuille ; fermée et jamais montrée, elle n'existe pas. */
export function putSheet(spec: SheetSpec): void {
  const at = sheets.findIndex((s) => s.id === spec.id);
  if (at < 0) {
    if (spec.visible) publish([...sheets, spec]);
    return;
  }
  publish(sheets.map((s, i) => (i === at ? spec : s)));
}

/** Son retour est fini : elle quitte l'écran. */
export function removeSheet(id: number): void {
  const spec = sheets.find((s) => s.id === id);
  if (!spec) return;
  publish(sheets.filter((s) => s.id !== id));
  spec.onClosed?.();
}

/** L'écran qui la portait n'est plus là : elle se referme d'elle-même. */
export function orphanSheet(id: number): void {
  const spec = sheets.find((s) => s.id === id);
  if (spec) putSheet({ ...spec, visible: false, onClose: () => undefined });
}

/** On part ailleurs d'un coup (une notification touchée) : ce qui était ouvert ne reste pas par-dessus l'écran qui arrive. */
export function closeSheets(): void {
  sheets.forEach((spec) => { if (spec.visible) spec.onClose(); });
}

function subscribe(notify: () => void): () => void {
  listeners.add(notify);
  return () => { listeners.delete(notify); };
}

export function useSheets(): readonly SheetSpec[] {
  return useSyncExternalStore(subscribe, () => sheets, () => sheets);
}

export function useSheetOpen(): boolean {
  return useSyncExternalStore(subscribe, () => sheets.some((s) => s.visible), () => false);
}
