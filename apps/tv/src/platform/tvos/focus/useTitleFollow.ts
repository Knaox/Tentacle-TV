import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { useNavigation } from "@react-navigation/native";
import { createTitleFollow, holdsArrival, type TitleFollow, type TitleRows } from "@tentacle-tv/tv-core";
import { isNavKey } from "../../../redesignWiring/nav/useRailState";
import type { FocusStore } from "./focusStore";
import type { RowRewindHandle } from "./useRowRewind";

/**
 * Le focus suit un TITRE quand une liste de la page change d'ordre — la règle de
 * tv-core (`focus/titleFollow.ts`), appliquée : ce qu'on vient de lire remonte en
 * tête de la bande, l'épisode vu laisse la place au suivant de sa série.
 *
 * `useTitleFollow` d'abord, avant tout ce qui lit une clé ; ses listes ensuite
 * (`useTitleRows`), quand la page les a ; et `follow` à l'écran
 * (`useRedesignScreen`), qui le lit au retour et depuis le rail.
 */
export function useTitleFollow(focus: FocusStore): TitleFollow {
  const [follow] = useState(createTitleFollow);
  const claim = useClaim(focus, follow);
  const navigation = useNavigation();
  useEffect(
    () =>
      focus.subscribe((key, focused, passing) => {
        if (!focused || passing || isNavKey(key) || holdsArrival(key) || !navigation.isFocused()) return;
        const back = follow.focus(key, Date.now());
        if (back) claim(back);
      }),
    [focus, follow, claim, navigation],
  );
  return follow;
}

/** Les listes de la page, par rangée. `rewind` : la rangée d'un titre passé en tête revient à son début, le focus n'y défile rien. */
export function useTitleRows(focus: FocusStore, follow: TitleFollow, rows: TitleRows, rewind?: RowRewindHandle | null): void {
  const claim = useClaim(focus, follow);
  const navigation = useNavigation();
  const start = useRef(rewind);
  start.current = rewind;
  // Dans le rendu même : aucun focus ne passe entre la liste neuve et la règle.
  useLayoutEffect(() => {
    const key = follow.update(rows, Date.now());
    // Couverte, la page se réclame à son retour ; focus ailleurs, elle ne le reprend pas.
    if (!key || !navigation.isFocused() || !follow.owns(focus.focusedKey())) return;
    if (key.endsWith(":0")) start.current?.toStart(key.slice(0, -2));
    claim(key);
  }, [focus, follow, rows, claim, navigation]);
}

/** Une seule réclamation à la fois : la dernière. */
function useClaim(focus: FocusStore, follow: TitleFollow): (key: string) => void {
  const cancel = useRef<(() => void) | null>(null);
  useEffect(() => () => cancel.current?.(), []);
  return useCallback((key: string) => {
    cancel.current?.();
    cancel.current = focus.claim(key, follow.aim(key));
  }, [focus, follow]);
}
