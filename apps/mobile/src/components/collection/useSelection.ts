/** Choisir plusieurs titres : `keys` absent tant qu'on ne choisit pas. */
import { useCallback, useMemo, useState } from "react";
import { haptic } from "@/utils/haptics";

export interface Selection {
  keys: ReadonlySet<string> | undefined;
  start: () => void;
  stop: () => void;
  toggle: (key: string) => void;
  /** Tout ce qui est montré, ou plus rien. */
  all: (shown: readonly string[]) => void;
}

export function useSelection(): Selection {
  const [keys, setKeys] = useState<ReadonlySet<string> | undefined>(undefined);
  const start = useCallback(() => setKeys(new Set()), []);
  const stop = useCallback(() => setKeys(undefined), []);
  const toggle = useCallback((key: string) => {
    haptic("select");
    setKeys((was) => {
      const next = new Set(was);
      if (!next.delete(key)) next.add(key);
      return next;
    });
  }, []);
  const all = useCallback((shown: readonly string[]) => setKeys((was) => (was?.size === shown.length ? new Set() : new Set(shown))), []);
  return useMemo(() => ({ keys, start, stop, toggle, all }), [keys, start, stop, toggle, all]);
}
