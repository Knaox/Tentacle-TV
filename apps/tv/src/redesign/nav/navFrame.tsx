import { createContext, useContext } from "react";
import type { SharedValue } from "react-native-reanimated";

/**
 * L'état de la barre pour ce qui se dessine DEDANS : ses entrées, et l'élément
 * posé au-dessus du profil (`NavRailProps.accessory` : « Mes demandes »).
 *
 * - `expanded` : la barre est ouverte (le focus y est) ;
 * - `openness` : l'ouverture, 0 → 1, sur le fil de l'interface — le panneau
 *   arrive avec elle, les icônes nues redeviennent pleines ;
 * - `clock` : les millisecondes écoulées depuis l'ouverture — chaque libellé y
 *   lit son propre départ, l'un après l'autre (`NavLabel`) ;
 * - `itemWidth` : la largeur d'une entrée MAINTENANT ;
 * - `labels` : les libellés sont dessinés — barre ouverte, et le temps qu'elle
 *   se replie ;
 * - `activeKey` : l'entrée de la page où l'on est ;
 * - `still` : la barre n'est qu'un DESSIN (« Votre barre ») — rien ne s'y vise.
 */
export interface NavFrame {
  expanded: boolean;
  openness: SharedValue<number>;
  clock: SharedValue<number>;
  itemWidth: number;
  labels: boolean;
  activeKey: string;
  still: boolean;
}

export const NavFrameContext = createContext<NavFrame | null>(null);

/** L'état de la barre, depuis un élément rendu dedans. */
export function useNavFrame(): NavFrame {
  const frame = useContext(NavFrameContext);
  if (!frame) throw new Error("useNavFrame : à utiliser dans un NavRail");
  return frame;
}
