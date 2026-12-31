import { useCallback, useEffect, useRef, useState } from "react";
import { FOCUS_REST_MS } from "@tentacle-tv/tv-core";
import { useForcedFocusKey } from "../focus/focusPreview";
import { NATIVE_RING } from "../focus/nativeRing";

export interface CardFocused {
  /** La carte a le focus — natif, ou figé par le banc. */
  focused: boolean;
  /** À poser sur le `FocusTarget` de la carte. */
  onTargetFocusChange: (focused: boolean) => void;
}

/**
 * L'état VISUEL du focus d'une carte — pas sa logique de focus.
 *
 * Sur tvOS, un focalisable RECOUVERT par ce qui dessine n'est plus proposé par
 * la recherche géométrique : la cible de la carte est un `FocusTarget` sans
 * rendu, posé AU-DESSUS de son image. Ce que la carte dessine (l'agrandissement,
 * la légende, l'indication de l'appui maintenu) lit donc le focus ici, qui
 * réunit le focus natif de la cible et le focus figé du banc.
 *
 * `onFocusChange` (la rangée : voisines qui reculent, fond teinté) l'apprend
 * une fois par changement — focus figé compris.
 *
 * Android TV : le natif trace le cadre (`focus/nativeRing`), et une carte qui ne
 * dessine rien d'autre au focus ne se redessine pas pour lui — `focused` reste
 * faux. Ce qu'elle change vraiment (une affiche grise qui reprend ses couleurs),
 * `rested` le demande : vrai une fois le focus POSÉ (tv-core `focus/focusRest`).
 */
export const useCardFocused: UseCardFocused = NATIVE_RING ? useRestedFocus : useFollowedFocus;

type UseCardFocused = (focusKey: string | undefined, onFocusChange?: (focused: boolean) => void, rested?: boolean) => CardFocused;

function useRestedFocus(_focusKey: string | undefined, onFocusChange?: (focused: boolean) => void, rested = false): CardFocused {
  const [focused, setFocused] = useState(false);
  const latest = useRef({ onFocusChange, rested });
  latest.current = { onFocusChange, rested };
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  useEffect(() => () => {
    if (timer.current) clearTimeout(timer.current);
  }, []);
  const onTargetFocusChange = useCallback((next: boolean) => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = next && latest.current.rested ? setTimeout(() => setFocused(true), FOCUS_REST_MS) : null;
    if (!next) setFocused(false);
    latest.current.onFocusChange?.(next);
  }, []);
  return { focused, onTargetFocusChange };
}

function useFollowedFocus(focusKey: string | undefined, onFocusChange?: (focused: boolean) => void): CardFocused {
  const forced = useForcedFocusKey();
  const [native, setNative] = useState(false);
  const focused = forced !== null ? focusKey !== undefined && forced === focusKey : native;

  // Un seul avis par changement : la rangée passe une fonction neuve à chaque rendu.
  const reported = useRef(false);
  useEffect(() => {
    if (reported.current === focused) return;
    reported.current = focused;
    onFocusChange?.(focused);
  }, [focused, onFocusChange]);

  const onTargetFocusChange = useCallback((next: boolean) => setNative(next), []);
  return { focused, onTargetFocusChange };
}
