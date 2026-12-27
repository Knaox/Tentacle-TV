import { createContext, useCallback, useMemo, useRef, type RefObject } from "react";
import { TextInput, type LayoutChangeEvent, type View } from "react-native";
import type Animated from "react-native-reanimated";
import { formReach, pageMove, type PageSize } from "./formReach";

/** Le bouton de la porte affichée, celui que le clavier ne doit pas cacher (`GateButton`). */
export const GateButtonPlace = createContext<RefObject<View | null> | null>(null);

/** Le temps qu'une page tournée met à se poser : sa largeur d'abord, puis son contenu, puis le clavier à sa nouvelle hauteur. */
const TURN_MS = 1000;

type Edges = { top: number; bottom: number };

/** Où une pièce de la page commence et finit, dans la page. */
function placeIn(page: View, piece: { measureLayout: View["measureLayout"] }): Promise<Edges | null> {
  return new Promise((resolve) => piece.measureLayout(page, (_x, top, _width, height) => resolve({ top, bottom: top + height }), () => resolve(null)));
}

/**
 * Le clavier s'ouvre, la page se raccourcit : elle monte d'elle-même jusqu'au bouton (`formReach`). Le système, lui,
 * s'arrête au champ, et laisse le bouton caché. Tournée clavier ouvert, elle se recale à chaque étape de la rotation :
 * de couché à debout elle s'allonge, et le clavier n'annonce rien. `scroll` : ce que le `ScrollView` de la porte
 * reçoit ; `button` : à donner à `GateButtonPlace`.
 */
export function useFormInReach(top: number) {
  const scroll = useRef<Animated.ScrollView>(null);
  const inner = useRef<View>(null);
  const button = useRef<View>(null);
  const view = useRef<PageSize>({ width: 0, height: 0 });
  const content = useRef(0);
  const turnedAt = useRef(-TURN_MS);
  const lastReach = useRef(0);

  const turning = useCallback(() => performance.now() - turnedAt.current < TURN_MS, []);

  const reach = useCallback(() => {
    const input = TextInput.State.currentlyFocusedInput();
    if (!input) return;
    const mine = ++lastReach.current;
    // À l'image suivante : le contenu a pris sa nouvelle hauteur.
    requestAnimationFrame(() => {
      const page = inner.current;
      if (mine !== lastReach.current || !page || !button.current) return;
      void Promise.all([placeIn(page, button.current), placeIn(page, input)]).then(([action, field]) => {
        if (mine !== lastReach.current || !action || !field) return;
        const y = formReach({ content: content.current, view: view.current.height, top, buttonBottom: action.bottom, fieldTop: field.top });
        scroll.current?.scrollTo({ y, animated: true });
      });
    });
  }, [top]);

  const onContentSizeChange = useCallback((_width: number, height: number) => {
    content.current = height;
    if (turning()) reach();
  }, [reach, turning]);
  const onLayout = useCallback((event: LayoutChangeEvent) => {
    const { width, height } = event.nativeEvent.layout;
    const move = pageMove(view.current, { width, height });
    view.current = { width, height };
    if (move === "turned") turnedAt.current = performance.now();
    if (move === "shorter" || turning()) reach();
  }, [reach, turning]);

  return useMemo(
    () => ({ button, scroll: { ref: scroll, innerViewRef: inner as RefObject<View>, onLayout, onContentSizeChange } }),
    [onLayout, onContentSizeChange],
  );
}
