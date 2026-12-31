import { useCallback, useEffect, useImperativeHandle, useRef } from "react";
import { StyleSheet, UIManager, View, findNodeHandle } from "react-native";
import type { EntryGuideViewProps } from "../../tvos/focus/entryGuideTypes";

/**
 * La vue d'un guide d'entrée, sur Android TV : ce que fait `TVFocusGuideView`
 * pour un guide à destinations, avec une poignée en plus. react-native-tvos perd
 * la `ref` de la sienne : un guide ne pouvait lâcher sa cible qu'après un rendu,
 * donc après le verrou qui le fait boucler (`focusLocks`). Une commande native,
 * elle, passe avant tout ce que le même lot change aux vues.
 */
export function EntryGuideView({ handle, destinations, style, ...props }: EntryGuideViewProps) {
  const view = useRef<View>(null);
  const aim = useCallback((targets: View[]) => {
    const guide = findNodeHandle(view.current);
    if (guide === null) return;
    const tags = targets.map((target) => findNodeHandle(target)).filter((tag) => tag !== null);
    UIManager.dispatchViewManagerCommand(guide, "setDestinations", [tags]);
  }, []);
  useImperativeHandle(handle, () => ({ aim }), [aim]);
  useEffect(() => aim(destinations), [aim, destinations]);
  return <View ref={view} {...props} collapsable={false} style={[styles.guide, style]} />;
}

const styles = StyleSheet.create({
  // Jamais vide : Android ne donne le focus qu'à une vue qui a une taille.
  guide: { minWidth: 1, minHeight: 1 },
});
