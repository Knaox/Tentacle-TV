/** Choisir plusieurs éléments d'une collection : le mode est-il ouvert ici, celui-ci est-il choisi ? */
import { useCallback, useMemo } from "react";
import { haptic } from "@/utils/haptics";
import { useViewScope } from "../act/ViewScope";
import { usePane } from "../view/paneStore";

export function usePicked(list: string, id: string): { picking: boolean; on: boolean; toggle: () => void } {
  const { pane } = useViewScope();
  const picking = usePane(pane, ({ picking: now }) => now?.list === list);
  const on = usePane(pane, ({ picking: now }) => now?.list === list && now.ids.has(id));
  const toggle = useCallback(() => {
    const now = pane.get().picking;
    if (now?.list !== list) return;
    haptic("select");
    const ids = new Set(now.ids);
    if (!ids.delete(id)) ids.add(id);
    pane.set({ picking: { list, ids } });
  }, [pane, list, id]);
  return useMemo(() => ({ picking, on, toggle }), [picking, on, toggle]);
}
