import { memo } from "react";
import { StyleSheet, View } from "react-native";
import type { ArtworkPalette } from "../color/artworkPalette";
import { PoolLayerView, useLayerPool } from "../motion/LayerStack";
import { effectOff } from "../render/measuredEffects";
import { RENDER } from "../render/renderProfile";
import { skinOfPalette } from "../skin/artworkSkin";
import { BRAND_SKIN } from "../skin/skin";
import { useSkinColors } from "../skin/SkinProvider";
import { useAmbientOf, type AmbientSource } from "./ambientSource";

// Interrupteur de MESURE (lot Lite) : l'app de mesure seulement, jamais l'app livrée.
const AMBIENT_OFF = effectOff("ambient");
/** Profil Lite (`ambientFollow: "fixed"`) : le fond ne suit rien. */
const FIXED = RENDER.ambientFollow === "fixed" || AMBIENT_OFF;

/**
 * Le fond d'une page : UN APLAT, le `bg` de la peau de l'œuvre
 * (`skinOfPalette`) — sombre, à peine teinté, de la même clarté quel que soit
 * le film. Ni lumière, ni dégradé, ni halo : l'image de la scène, quand il y
 * en a une, se pose par-dessus avec son seul voile (`scene/SceneArt`).
 *
 * L'œuvre change, la nouvelle couleur entre en fondu sur l'ancienne, dans une
 * réserve de calques réutilisés (`motion/LayerStack`) : rien ne se crée, rien
 * ne se peint — un aplat ne coûte que sa composition. À l'arrêt, rien ne
 * s'anime. En Lite, la couleur du thème, et rien d'autre.
 */
export interface AmbientBackdropProps {
  palette: ArtworkPalette;
  /** Sans effet : la force des lumières d'avant. Reste accepté pour les appels d'avant. */
  intensity?: number;
}

export const AmbientBackdrop = memo(function AmbientBackdrop({ palette }: AmbientBackdropProps) {
  const ground = useSkinColors(BRAND_SKIN).bg;
  const film = useSkinColors(skinOfPalette(palette)).bg;
  const color = FIXED ? ground : film;
  const layers = useLayerPool(color, color, 3);
  return (
    <View pointerEvents="none" style={[StyleSheet.absoluteFill, { backgroundColor: ground }]}>
      {FIXED ? null : layers.map((layer) => (
        <PoolLayerView key={layer.slot} present={layer.present} motion="ambient">
          <View style={[StyleSheet.absoluteFill, { backgroundColor: layer.item }]} />
        </PoolLayerView>
      ))}
    </View>
  );
});

/**
 * Le fond d'un écran dont la couleur SUIT LE FOCUS sans le redessiner : celle
 * de `source` (la carte focalisée, `ambientSource`), sinon `palette` (le
 * héros, la première carte). En Lite, la source est ignorée (`useAmbientOf`).
 */
export const LiveAmbientBackdrop = memo(function LiveAmbientBackdrop({ source, palette }: AmbientBackdropProps & { source?: AmbientSource }) {
  return <AmbientBackdrop palette={useAmbientOf(source, palette)} />;
});
