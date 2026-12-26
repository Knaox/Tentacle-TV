import { useSafeAreaInsets } from "react-native-safe-area-context";
import { barFootprint } from "@/kit/shell/barGeometry";
import { useShell } from "@/kit/shell/shellStore";
import { useKitSize } from "@/kit/theme";

/**
 * Ce que la barre du bas prend au pied de l'écran, zone sûre et mini-lecteur compris (rien sur tablette :
 * la colonne est à gauche). Le contenu passe DESSOUS ; ne la réserve que ce qui est ancré en bas, et les
 * pages d'extension, qui n'ont aucun moyen de la mesurer dans leur WebView (`pluginHtmlTemplate`).
 * Un écran neuf prend `useShellInsets`.
 */
export function useGlassTabBarHeight(): number {
  const { bottom } = useSafeAreaInsets();
  const { pad } = useKitSize();
  const mini = useShell((s) => s.miniShown);
  return pad ? Math.max(bottom, 10) : barFootprint(bottom, mini);
}
