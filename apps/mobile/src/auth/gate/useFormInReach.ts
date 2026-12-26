import { createContext, useCallback, useMemo, useRef, type RefObject } from "react";
import { TextInput, type LayoutChangeEvent, type View } from "react-native";
import type Animated from "react-native-reanimated";
import { formReach } from "./formReach";

/** Le bouton de la porte affichée, celui que le clavier ne doit pas cacher (`GateButton`). */
export const GateButtonPlace = createContext<RefObject<View | null> | null>(null);

type Edges = { top: number; bottom: number };

/** Où une pièce de la page commence et finit, dans la page. */
function placeIn(page: View, piece: { measureLayout: View["measureLayout"] }): Promise<Edges | null> {
  return new Promise((resolve) => piece.measureLayout(page, (_x, top, _width, height) => resolve({ top, bottom: top + height }), () => resolve(null)));
}

/**
 * Le clavier s'ouvre, la page se raccourcit : elle monte d'elle-même jusqu'au bouton (`formReach`). Le système, lui,
 * s'arrête au champ, et laisse le bouton caché. `scroll` : ce que le `ScrollView` de la porte reçoit ; `button` : à
 * donner à `GateButtonPlace`.
 */
export function useFormInReach(top: number) {
  const scroll = useRef<Animated.ScrollView>(null);
  const inner = useRef<View>(null);
  const button = useRef<View>(null);
  const view = useRef(0);
  const content = useRef(0);

  const onContentSizeChange = useCallback((_width: number, height: number) => { content.current = height; }, []);
  const onLayout = useCallback((event: LayoutChangeEvent) => {
    const before = view.current;
    view.current = event.nativeEvent.layout.height;
    const input = TextInput.State.currentlyFocusedInput();
    if (view.current >= before || !input) return;
    // À l'image suivante : le contenu a pris sa nouvelle hauteur.
    requestAnimationFrame(() => {
      const page = inner.current;
      if (!page || !button.current) return;
      void Promise.all([placeIn(page, button.current), placeIn(page, input)]).then(([action, field]) => {
        if (!action || !field) return;
        const y = formReach({ content: content.current, view: view.current, top, buttonBottom: action.bottom, fieldTop: field.top });
        scroll.current?.scrollTo({ y, animated: true });
      });
    });
  }, [top]);

  return useMemo(
    () => ({ button, scroll: { ref: scroll, innerViewRef: inner as RefObject<View>, onLayout, onContentSizeChange } }),
    [onLayout, onContentSizeChange],
  );
}
