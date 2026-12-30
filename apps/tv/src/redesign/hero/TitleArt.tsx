import { memo } from "react";
import { Image } from "react-native";
import { DisplayTitle } from "../text/DisplayTitle";
import { useImageAspect } from "./useImageAspect";

/**
 * Le titre d'une œuvre en grand : son logo quand Jellyfin en a un (aligné à
 * gauche, à sa vraie proportion, borné en largeur ET en hauteur), sinon le
 * titre en condensée, au plus grand corps qui tient (`DisplayTitle`) — aussi
 * quand `acceptsLogo` refuse son logo (trop étroit pour se lire, tv-core
 * `previewZoneUsesLogo`).
 */
export const TitleArt = memo(function TitleArt({ title, logoUri, maxWidth, maxHeight, fontSize = 116, lines = 2, color, acceptsLogo }: {
  title: string;
  logoUri?: string;
  maxWidth: number;
  /** La hauteur du logo ; le titre écrit suit son corps. */
  maxHeight: number;
  /** Le plus grand corps du titre écrit. */
  fontSize?: number;
  lines?: number;
  color?: string;
  /** Le logo de ce rapport largeur / hauteur se pose ; sinon, le titre écrit. */
  acceptsLogo?: (aspect: number) => boolean;
}) {
  const aspect = useImageAspect(logoUri, 2.8);
  if (logoUri && (!acceptsLogo || acceptsLogo(aspect))) {
    const width = Math.min(maxWidth, maxHeight * aspect);
    return (
      <Image
        source={{ uri: logoUri }}
        style={{ width, height: width / aspect }}
        resizeMode="contain"
        accessibilityLabel={title}
        fadeDuration={0}
      />
    );
  }
  return <DisplayTitle width={maxWidth} max={fontSize} lines={lines} color={color}>{title}</DisplayTitle>;
});
