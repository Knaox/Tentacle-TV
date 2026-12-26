import { useCallback, useMemo, useRef } from "react";
import { TextInput, type LayoutChangeEvent, type ScrollView, type View } from "react-native";
import { formReach } from "./formReach";

/**
 * Le clavier s'ouvre, la page se raccourcit : elle monte d'elle-même jusqu'au bouton (`formReach`). Le système, lui,
 * s'arrête au champ, et laisse le bouton caché. Rend ce que le `ScrollView` de la porte reçoit.
 */
export function useFormInReach() {
  const scroll = useRef<ScrollView>(null);
  const inner = useRef<View>(null);
  const view = useRef(0);
  const content = useRef(0);

  const onContentSizeChange = useCallback((_width: number, height: number) => { content.current = height; }, []);
  const onLayout = useCallback((event: LayoutChangeEvent) => {
    const before = view.current;
    view.current = event.nativeEvent.layout.height;
    const field = TextInput.State.currentlyFocusedInput();
    if (view.current >= before || !field) return;
    // À l'image suivante : le contenu a pris sa nouvelle hauteur.
    requestAnimationFrame(() => {
      const page = inner.current;
      if (!page) return;
      field.measureLayout(page, (_x, fieldTop) => {
        scroll.current?.scrollTo({ y: formReach({ content: content.current, view: view.current, fieldTop }), animated: true });
      });
    });
  }, []);

  return useMemo(() => ({ ref: scroll, innerViewRef: inner as React.RefObject<View>, onLayout, onContentSizeChange }), [onLayout, onContentSizeChange]);
}
