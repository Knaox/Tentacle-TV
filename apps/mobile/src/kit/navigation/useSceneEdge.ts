/**
 * Un écran qui s'ouvre sur une image dit à la coquille où commence sa page (`PageBelow` le mesure) : l'heure du
 * téléphone, le voile de l'en-tête et ses petits verres changent quand elle passe dessous, jamais avant. Posé par
 * `ScreenScroll` ; un écran qui défile avec sa propre liste l'appelle lui-même, à l'intérieur de sa peau.
 */
import { useContext, useEffect, useId } from "react";
import { NavigationContext } from "@react-navigation/native";
import { runOnUI, useAnimatedReaction } from "react-native-reanimated";
import { NOBODY, useShellMotion } from "../shell/ShellMotion";
import { usePageEdge } from "../theme";

export function useSceneEdge(): void {
  const edge = usePageEdge();
  const shared = useShellMotion()?.edge ?? null;
  const navigation = useContext(NavigationContext);
  const me = useId();

  useEffect(() => {
    if (!shared) return undefined;
    const take = () => runOnUI(() => { "worklet"; shared.value = { by: me, at: edge.value }; })();
    // Seulement si la place est encore à lui : l'écran suivant a pu la prendre avant qu'il ne l'apprenne.
    const leave = () => runOnUI(() => { "worklet"; if (shared.value.by === me) shared.value = NOBODY; })();
    if (!navigation || navigation.isFocused()) take();
    const offFocus = navigation?.addListener("focus", take);
    const offBlur = navigation?.addListener("blur", leave);
    return () => { offFocus?.(); offBlur?.(); leave(); };
  }, [shared, navigation, edge, me]);

  useAnimatedReaction(() => edge.value, (at) => {
    if (shared && shared.value.by === me && shared.value.at !== at) shared.value = { by: me, at };
  }, [shared, me]);
}
