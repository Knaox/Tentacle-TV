import type { StyleProp, ViewStyle } from "react-native";
import type { ArtworkPalette } from "../color/artworkPalette";

/**
 * AUCUN HALO autour d'une image (« Mue TV ») : la couleur du film est dans le
 * fond de la page (`SkinProvider`, `AmbientBackdrop`), plus autour des cadres.
 * Ne rend plus rien ; une vue qui l'appelle encore peut le retirer.
 */
export interface ArtworkHaloProps {
  width: number;
  height: number;
  radius: number;
  palette: ArtworkPalette;
  spread?: number;
  opacity?: number;
  blur?: number;
  style?: StyleProp<ViewStyle>;
}

export function ArtworkHalo(_: ArtworkHaloProps): null {
  return null;
}
