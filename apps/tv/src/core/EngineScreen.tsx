import type { ReactNode } from "react";
import { useIsFocused } from "@react-navigation/native";
import { CoreScreenActive } from "@tentacle-tv/api-client";

/**
 * Dit aux crochets du moteur si l'écran est DEVANT. La pile garde montés les écrans qu'elle recouvre (l'accueil sous une
 * fiche, sous le lecteur) : sans cela, chacun se relirait à chaque nouvelle, pour personne. Posé une fois autour de chaque
 * écran (`AppNavigator`) : un écran n'a rien à faire. Seuls ses crochets l'apprennent, l'écran ne se redessine pas.
 */
export function EngineScreen({ children }: { children: ReactNode }) {
  return <CoreScreenActive active={useIsFocused()}>{children}</CoreScreenActive>;
}
