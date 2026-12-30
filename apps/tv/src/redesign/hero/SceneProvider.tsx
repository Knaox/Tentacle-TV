import { createContext, memo, useContext, useMemo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { RENDER } from "../render/renderProfile";
import { skinOfPalette } from "../skin/artworkSkin";
import { BRAND_SKIN } from "../skin/skin";
import { SkinProvider, useSkinColors } from "../skin/SkinProvider";
import type { HeroModel } from "./heroTypes";
import { useSceneLayers, type SceneItem, type SceneLayers } from "./useSceneLayers";

/**
 * La page prend la COULEUR du titre de sa scène : la peau de son image
 * (`skinOfPalette`) pour tout ce qui s'écrit dessus, et le décor en fondu
 * (`useSceneLayers`) partagé par la couleur de la page (`SceneBackground`,
 * fixe, derrière la bande-annonce) et l'image de la scène (`SceneArtwork`,
 * qui défile avec elle). Sans titre : la peau de la marque.
 */
/** Profil Lite (`ambientFollow: "fixed"`) : la page garde la couleur de la marque, rien ne la change. */
const FIXED = RENDER.ambientFollow === "fixed";

const SceneContext = createContext<SceneLayers | null>(null);
const StillContext = createContext(false);

export function useScene(): SceneLayers | null {
  return useContext(SceneContext);
}

/** L'image ne dérive pas encore. */
export function useSceneStill(): boolean {
  return useContext(StillContext);
}

export function SceneProvider({ hero, still = false, children }: { hero: HeroModel | null; still?: boolean; children: ReactNode }) {
  const skin = hero && !FIXED ? skinOfPalette(hero.palette) : BRAND_SKIN;
  const colors = useSkinColors(skin);
  const uri = hero?.backdropUri ?? null;
  const shown = hero !== null;
  const item = useMemo<SceneItem | null>(() => (shown ? { key: `${uri ?? ""}|${colors.bg}`, uri, colors } : null), [shown, uri, colors]);
  const layers = useSceneLayers(item);
  return (
    <SkinProvider skin={skin}>
      <SceneContext.Provider value={layers}>
        <StillContext.Provider value={still}>{children}</StillContext.Provider>
      </SceneContext.Provider>
    </SkinProvider>
  );
}

/** La couleur de la page, bord à bord : deux aplats, le neuf en fondu par-dessus l'ancien. */
export const SceneBackground = memo(function SceneBackground() {
  const scene = useScene();
  const rest = useSkinColors(BRAND_SKIN).bg;
  return (
    <View pointerEvents="none" style={[StyleSheet.absoluteFill, { backgroundColor: rest }]}>
      {scene?.order.map((layer) => {
        const item = scene.items[layer];
        return item ? <Plain key={layer} color={item.colors.bg} opacity={scene.opacities[layer]} /> : null;
      })}
    </View>
  );
});

function Plain({ color, opacity }: { color: string; opacity: SharedValue<number> }) {
  const style = useAnimatedStyle(() => ({ opacity: opacity.value }));
  return <Animated.View style={[StyleSheet.absoluteFill, { backgroundColor: color }, style]} />;
}
