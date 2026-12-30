import { useEffect, useState } from "react";
import { HERO_SCENE_DELAY_MS, heldIndex, heroStripEntry, heroStripIndexOf, type RowTitle, type TitleFollow } from "@tentacle-tv/tv-core";
import type { FocusStore } from "../../platform/tvos/focus/focusStore";
import { useSectionEntry } from "../../platform/tvos/focus/sectionEntry";

/**
 * La vignette que la scène montre (tv-core `hero/heroStrip.ts`) : celle qui a le
 * focus, tenue un instant (`HERO_SCENE_DELAY_MS`), puis la dernière quand le
 * focus est parti aux rangées — d'où HAUT la retrouve (l'entrée de
 * `section:hero`).
 *
 * Elle retient un TITRE, celui de la vignette AU MOMENT du focus : la bande change
 * sous elle (une reprise qu'on vient de lire remonte en tête), la scène le suit.
 * Un focus délogé par ce changement, que la page rend à son titre (`follow`), ne
 * compte pas.
 */
export function useStripIndex(focus: FocusStore, titles: readonly RowTitle[], follow: TitleFollow): number {
  const [aimed, setAimed] = useState<{ index: number; title: RowTitle | null }>({ index: 0, title: null });
  const index = heldIndex(aimed.title, aimed.index, titles);
  useEffect(() => {
    let timer: ReturnType<typeof setTimeout> | null = null;
    const stop = () => {
      if (timer) clearTimeout(timer);
      timer = null;
    };
    const leave = focus.subscribe((key, focused, passing) => {
      if (!focused || passing || follow.keyNow(key) !== key) return;
      stop();
      const at = heroStripIndexOf(key);
      const title = at === null ? null : follow.titleOn(key);
      if (at !== null) timer = setTimeout(() => setAimed({ index: at, title }), HERO_SCENE_DELAY_MS);
    });
    return () => {
      stop();
      leave();
    };
  }, [focus, follow]);
  useSectionEntry(focus, "section:hero", heroStripEntry(index, titles.length));
  return index;
}
