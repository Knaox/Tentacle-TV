import { useEffect, useRef } from "react";
import { useNavigation } from "@react-navigation/native";
import type { FocusStore } from "../../platform/tvos/focus/focusStore";
import { useServerReachability } from "../../hooks/serverReachability";

/**
 * Le voile hors ligne s'en va (le serveur répond de nouveau) : son bouton emporte le focus avec lui, et tvOS le poserait
 * sur ce qui est le plus haut à l'écran — « Rechercher », qui ouvrait la barre par-dessus la page. La page affichée
 * reprend donc son contenu, dans le même geste. Seulement si personne n'y tient le focus : le voile n'a pas toujours paru.
 */
export function useContentAfterOutage(focus: FocusStore, focusContent: () => void): void {
  const { reachable } = useServerReachability();
  const navigation = useNavigation();
  const wasReachable = useRef(reachable);
  useEffect(() => {
    const returned = reachable && !wasReachable.current;
    wasReachable.current = reachable;
    if (returned && navigation.isFocused() && focus.focusedKey() === null) focusContent();
  }, [reachable, navigation, focus, focusContent]);
}
