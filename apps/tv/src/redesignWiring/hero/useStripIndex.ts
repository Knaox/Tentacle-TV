import { useCallback, useEffect, useRef, useState } from "react";
import { HERO_SCENE_DELAY_MS, heroStripEntry, heroStripFollow, heroStripIndexOf, heroStripKey } from "@tentacle-tv/tv-core";
import type { FocusStore } from "../../platform/tvos/focus/focusStore";
import { useSectionEntry } from "../../platform/tvos/focus/sectionEntry";

/**
 * La vignette que la scène montre (tv-core `hero/heroStrip.ts`) : celle qui a le
 * focus, tenue un instant (`HERO_SCENE_DELAY_MS`), puis la dernière quand le
 * focus est parti aux rangées — d'où HAUT la retrouve (l'entrée de
 * `section:hero`).
 *
 * La bande change sous elle (une reprise qu'on vient de lire remonte en tête) :
 * la scène et le focus suivent leur titre. `returnKey` le dit aussi à l'écran
 * qui revient devant, dont la dernière clé peut être l'ancienne place.
 */
export interface StripIndex {
  index: number;
  /** La clé à viser au retour sur l'écran, à la place de la dernière de contenu. */
  returnKey: (contentKey: string | null) => string | null;
}

export function useStripIndex(focus: FocusStore, ids: readonly string[]): StripIndex {
  const [aimed, setAimed] = useState<{ index: number; id: string | null }>({ index: 0, id: null });
  const index = heroStripFollow(aimed.id, aimed.index, ids);
  const live = useRef({ ids, index });
  live.current = { ids, index };

  useEffect(() => {
    let timer: ReturnType<typeof setTimeout> | null = null;
    const stop = () => {
      if (timer) clearTimeout(timer);
      timer = null;
    };
    const leave = focus.subscribe((key, focused, passing) => {
      if (!focused || passing) return;
      stop();
      const at = heroStripIndexOf(key);
      if (at !== null) timer = setTimeout(() => setAimed({ index: at, id: live.current.ids[at] ?? null }), HERO_SCENE_DELAY_MS);
    });
    return () => {
      stop();
      leave();
    };
  }, [focus]);

  // Le titre a changé de place sous le focus : le focus le suit.
  const placed = useRef(index);
  useEffect(() => {
    if (placed.current === index) return undefined;
    placed.current = index;
    const held = heroStripIndexOf(focus.focusedKey());
    return held !== null && aimed.index !== index && held === aimed.index ? focus.claim(heroStripKey(index)) : undefined;
  }, [focus, index, aimed.index]);

  useSectionEntry(focus, "section:hero", heroStripEntry(index, ids.length));
  const returnKey = useCallback((contentKey: string | null) => (heroStripIndexOf(contentKey) !== null ? heroStripKey(live.current.index) : contentKey), []);
  return { index, returnKey };
}
