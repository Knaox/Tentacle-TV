import { useCallback, useEffect } from "react";
import { useNavigation } from "@react-navigation/native";
import { SCREEN_ERROR_FOCUS } from "@tentacle-tv/tv-core";
import { FocusBindingProvider } from "../../redesign/focus/focusBinding";
import { ScreenErrorView } from "../../redesign/screens/overlays/ScreenErrorView";
import { railNavigate } from "../../navigation/railNavigate";
import type { RouteLike } from "../../navigation/routeRailKey";
import { useFocusStore } from "../../platform/tvos/focus/focusStore";

/**
 * Ce que la frontière d'erreur montre à la place d'un écran tombé :
 * `ScreenErrorView` — la mascotte triste, « Réessayer » (l'écran est remonté)
 * et « Retour ». Celui-ci recule d'un écran ; sur un écran racine, il va à
 * l'accueil ; sur l'accueil et à la racine de l'app, il n'y en a pas.
 * Le focus entre sur « Réessayer » (tv-core `panels/overlayFocus`). Le détail
 * technique part au journal, pas à l'écran.
 */
interface Props {
  error: Error | null;
  /** La route de l'écran enveloppé ; absente à la racine de l'app. */
  route?: RouteLike;
  onRetry: () => void;
}

export function ScreenErrorRedesign({ error, route, onRetry }: Props) {
  useEffect(() => {
    if (error) console.warn(`[écran] ${route?.name ?? "racine"} : ${error.name}: ${error.message}`);
  }, [error, route?.name]);
  return route ? <RoutedError route={route} onRetry={onRetry} /> : <Surface onRetry={onRetry} />;
}

function RoutedError({ route, onRetry }: { route: RouteLike; onRetry: () => void }) {
  const navigation = useNavigation();
  const canGoBack = navigation.canGoBack();
  const back = useCallback(() => (canGoBack ? navigation.goBack() : railNavigate("Home")), [navigation, canGoBack]);
  return <Surface onRetry={onRetry} onBack={canGoBack || route.name !== "Home" ? back : undefined} />;
}

function Surface({ onRetry, onBack }: { onRetry: () => void; onBack?: () => void }) {
  const store = useFocusStore();
  useEffect(() => store.claim(SCREEN_ERROR_FOCUS.entry), [store]);
  return (
    <FocusBindingProvider bind={store.binder}>
      <ScreenErrorView onRetry={onRetry} onBack={onBack} />
    </FocusBindingProvider>
  );
}
