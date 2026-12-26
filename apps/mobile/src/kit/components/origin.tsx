import type { ReactElement } from "react";
import type { StyleProp, ViewStyle } from "react-native";

// Le fichier, pas `../navigation` : la navigation se dessine avec le kit, son index ferait un cercle.
import { Origin } from "../navigation/Origin";
import type { PictureSource } from "./Picture";

/**
 * D'OÙ PART UNE IMAGE. Toute image du kit qui porte un `origin` (`media:<id>`, `album:<id>`, `person:<id>`) s'entoure de
 * l'enveloppe de `kit/navigation` : l'écran qu'elle ouvre part d'elle, et y revient à sa place. Sans `origin`, rien de plus
 * dans l'arbre. L'enveloppe prend la place de l'image : c'est elle qui reçoit son `style`.
 */
export function withOrigin(
  origin: string | undefined, image: PictureSource | null | undefined, radius: number, style: StyleProp<ViewStyle>,
  picture: (style: StyleProp<ViewStyle>) => ReactElement,
): ReactElement {
  if (!origin) return picture(style);
  return <Origin id={origin} image={image} radius={radius} style={style}>{picture(null)}</Origin>;
}
