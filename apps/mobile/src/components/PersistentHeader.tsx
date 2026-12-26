import { useSafeAreaInsets } from "react-native-safe-area-context";
import { headerFootprint } from "@/kit/shell/useShellInsets";
import { useKitSize } from "@/kit/theme";

/**
 * L'en-tête des onglets est celui de la coquille (`kit/shell/ShellHeader`). Ce fichier ne garde que ce que
 * les écrans d'aujourd'hui en lisent ; un écran neuf prend `useShellInsets`.
 */

/** La barre d'une page empilée d'aujourd'hui (la fiche), hors zone sûre. */
export const HEADER_BAR_HEIGHT = 44;

/** L'en-tête ne remonte plus quand la barre se replie : rien n'a à le suivre. */
export const HEADER_COLLAPSE_SHIFT = 0;

/** Du haut de l'écran au premier contenu d'un onglet. */
export function useHeaderHeight(): number {
  const { top } = useSafeAreaInsets();
  const { pad } = useKitSize();
  return headerFootprint(top, pad);
}
