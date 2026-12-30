import { useEffect, useState } from "react";
import { HERO_SCENE_DELAY_MS, heroStripEntry, heroStripIndexOf, heroStripShown } from "@tentacle-tv/tv-core";
import type { FocusStore } from "../../platform/tvos/focus/focusStore";
import { useSectionEntry } from "../../platform/tvos/focus/sectionEntry";

/**
 * La vignette que la scène montre : celle qui a le focus, tenue un instant
 * (`HERO_SCENE_DELAY_MS`), puis la dernière quand le focus est parti aux rangées
 * — d'où HAUT la retrouve (l'entrée de `section:hero`). La règle : tv-core
 * `hero/heroStrip.ts`.
 */
export function useStripIndex(focus: FocusStore, count: number): number {
  const [index, setIndex] = useState(0);
  useEffect(() => {
    let timer: ReturnType<typeof setTimeout> | null = null;
    const stop = () => {
      if (timer) clearTimeout(timer);
      timer = null;
    };
    const leave = focus.subscribe((key, focused, passing) => {
      if (!focused || passing) return;
      stop();
      const aimed = heroStripIndexOf(key);
      if (aimed !== null) timer = setTimeout(() => setIndex(aimed), HERO_SCENE_DELAY_MS);
    });
    return () => {
      stop();
      leave();
    };
  }, [focus]);
  const shown = heroStripShown(index, count);
  useSectionEntry(focus, "section:hero", heroStripEntry(shown, count));
  return shown;
}
