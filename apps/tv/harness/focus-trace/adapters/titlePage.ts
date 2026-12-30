import type { RowTitle } from "@tentacle-tv/tv-core";
import type { FocusStore } from "../../../src/platform/tvos/focus/focusStore";
import { useEntryFocus } from "../../../src/platform/tvos/focus/useEntryFocus";
import { useTitleFollow, useTitleRows } from "../../../src/platform/tvos/focus/useTitleFollow";
import { useStripIndex } from "../../../src/redesignWiring/hero/useStripIndex";

export interface PageUnderTest {
  contentKey: () => string | null;
  /** La vignette que la scène montre ; `null` : la page essayée n'a pas de bande. */
  scene: () => number | null;
}

const NONE: readonly RowTitle[] = [];

/** Le câblage de l'Accueil (`HomeRedesign`, `useRedesignScreen`), réduit au focus. */
export function usePage(focus: FocusStore, rows: ReadonlyMap<string, readonly RowTitle[]>, row: string): PageUnderTest {
  const follow = useTitleFollow(focus);
  const index = useStripIndex(focus, rows.get("hero") ?? NONE, follow);
  const { contentKey } = useEntryFocus(focus, row === "hero" ? "hero:primary" : `${row}:0`, undefined, follow);
  useTitleRows(focus, follow, rows);
  return { contentKey, scene: () => (row === "hero" ? index : null) };
}
