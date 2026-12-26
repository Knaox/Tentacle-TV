import type { ComponentType } from "react";
import { Redirect } from "expo-router";

/**
 * La galerie du kit (`/dev/kit?page=cartes&skin=spring&mode=light`). Développement et builds du chantier seulement
 * (`EXPO_PUBLIC_TENTACLE_GALLERY=1`) : la condition s'écrit ICI en toutes lettres, pour que Metro la réduise à `false` et
 * retire le `require` d'une app livrée au public, avant même de chercher ce qu'il charge.
 */
const Gallery: ComponentType | null = __DEV__ || process.env.EXPO_PUBLIC_TENTACLE_GALLERY === "1"
  ? require("../../src/kit/gallery/GalleryScreen").GalleryScreen
  : null;

export default function KitGalleryRoute() {
  return Gallery ? <Gallery /> : <Redirect href="/" />;
}
