/**
 * Plusieurs pages dans un même onglet : une seule est devant. Les pièces du kit (l'en-tête, la barre qui se replie, l'image
 * sous l'heure) demandent à la navigation si leur écran l'est ; ici elle répond pour LA PAGE, pas pour l'onglet. Sans cela,
 * l'en-tête gardait les couleurs de la page qu'on vient de quitter.
 */
import { useContext, useEffect, useMemo, useRef, type ComponentProps, type ReactNode } from "react";
import { NavigationContext } from "@react-navigation/native";

type Navigation = NonNullable<ComponentProps<typeof NavigationContext.Provider>["value"]>;
type Tell = () => void;

export function PaneFocus({ active, children }: { active: boolean; children: ReactNode }) {
  const navigation = useContext(NavigationContext);
  const now = useRef(active);
  now.current = active;
  const watchers = useRef({ focus: new Set<Tell>(), blur: new Set<Tell>() }).current;

  const pane = useMemo(() => {
    if (!navigation) return undefined;
    const addListener = (type: string, tell: Tell) => {
      if (type !== "focus" && type !== "blur") return navigation.addListener(type as "focus", tell);
      // L'onglet revient ou s'en va : seule la page de devant le sait.
      const off = navigation.addListener(type, () => { if (now.current) tell(); });
      watchers[type].add(tell);
      return () => { off(); watchers[type].delete(tell); };
    };
    return Object.assign(Object.create(navigation) as Navigation, { isFocused: () => now.current && navigation.isFocused(), addListener });
  }, [navigation, watchers]);

  const was = useRef(active);
  useEffect(() => {
    if (was.current === active) return;
    was.current = active;
    if (navigation && !navigation.isFocused()) return;
    [...watchers[active ? "focus" : "blur"]].forEach((tell) => tell());
  }, [active, navigation, watchers]);

  return pane ? <NavigationContext.Provider value={pane}>{children}</NavigationContext.Provider> : <>{children}</>;
}
