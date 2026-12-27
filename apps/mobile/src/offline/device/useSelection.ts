/** Choisir plusieurs titres prêts : des fichiers cochés. Ce qui n'est plus là sort de la sélection. */
import { useCallback, useMemo, useState } from "react";

export interface Selection {
  /** `null` : on ne choisit pas. */
  chosen: ReadonlySet<number> | null;
  start: () => void;
  stop: () => void;
  /** Toute une ligne : ses fichiers entrent, ou sortent s'ils y étaient tous. */
  toggle: (files: readonly number[]) => void;
}

export const hasAll = (chosen: ReadonlySet<number>, files: readonly number[]): boolean => files.length > 0 && files.every((file) => chosen.has(file));

export function toggled(chosen: ReadonlySet<number>, files: readonly number[]): ReadonlySet<number> {
  const next = new Set(chosen);
  const out = hasAll(chosen, files);
  for (const file of files) {
    if (out) next.delete(file);
    else next.add(file);
  }
  return next;
}

export function useSelection(present: readonly number[]): Selection {
  const [picked, setPicked] = useState<ReadonlySet<number> | null>(null);
  const chosen = useMemo(() => (picked === null ? null : new Set(present.filter((file) => picked.has(file)))), [picked, present]);
  const start = useCallback(() => setPicked(new Set()), []);
  const stop = useCallback(() => setPicked(null), []);
  const toggle = useCallback((files: readonly number[]) => setPicked((known) => (known === null ? known : toggled(known, files))), []);
  return useMemo(() => ({ chosen, start, stop, toggle }), [chosen, start, stop, toggle]);
}
