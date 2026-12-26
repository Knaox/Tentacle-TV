import { memo, type ReactNode } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import { Image } from "expo-image";
import Animated from "react-native-reanimated";

import { DarkSkin, useGutters, useKitSize, useSkin } from "../theme";
import { withOrigin } from "./origin";
import type { PictureProps, PictureSource } from "./Picture";
import { SkinFade } from "./SkinGradient";

export interface SceneProps {
  picture?: PictureSource | null;
  focus?: PictureProps["focus"];
  /** La hauteur, en points. `useSceneHeight` donne celles de la maquette. */
  height: number;
  /** Ce qui se pose en bas : le titre, les précisions, les gestes. */
  children?: ReactNode;
  /** À la place de l'image : une affiche floutée, une salle. */
  art?: ReactNode;
  /** Ce qui bouge l'image sous le doigt (parallaxe) : un style animé de transformation. */
  artStyle?: StyleProp<ViewStyle>;
  /** `media:<id>` : la fiche part de cette image. */
  origin?: string;
  /** L'espace sous le contenu. */
  bottom?: number;
  style?: StyleProp<ViewStyle>;
}

/**
 * LA SCÈNE : l'image prend tout, le titre s'y pose. Elle reste sombre en thème clair, et rejoint alors la page par un long
 * dégradé (`Shore`) : jamais un voile blanc sur une image.
 */
export const Scene = memo(function Scene({ picture, focus, height, children, art, artStyle, origin, bottom, style }: SceneProps) {
  const { left, right } = useGutters();
  const { pad } = useKitSize();
  return (
    <DarkSkin>
      <SceneGround height={height} style={style}>
        <Animated.View style={[StyleSheet.absoluteFill, artStyle]}>
          {art ?? (picture ? withOrigin(origin, picture, 0, StyleSheet.absoluteFill, () => (
            <Image
              source={picture} style={StyleSheet.absoluteFill} contentFit="cover" priority="high" transition={FADE} accessible={false}
              contentPosition={focus ? { left: `${Math.round(focus.x * 100)}%`, top: `${Math.round(focus.y * 100)}%` } : undefined}
            />
          )) : null)}
        </Animated.View>
        <SkinFade role="stage" at={UP_AT} alphas={UP} style={StyleSheet.absoluteFill} />
        <SkinFade role="stage" at={DOWN_AT} alphas={DOWN} style={st.top} />
        {/* Sur tablette, le texte vit à gauche : l'ombre vient aussi de ce côté. */}
        {pad ? <SkinFade role="stage" horizontal at={SIDE_AT} alphas={SIDE} style={StyleSheet.absoluteFill} /> : null}
        <View pointerEvents="box-none" style={[st.content, { left, right, bottom: bottom ?? (pad ? 26 : 18) }]}>{children}</View>
      </SceneGround>
    </DarkSkin>
  );
});

function SceneGround({ height, style, children }: { height: number; style?: StyleProp<ViewStyle>; children: ReactNode }) {
  const { styles } = useSkin();
  return <Animated.View style={[{ height, overflow: "hidden" }, style, styles.fill.stage]}>{children}</Animated.View>;
}

/** Les arrêts de la maquette : plein en bas, plus rien aux deux tiers. */
const UP_AT = [0, 0.32, 0.56, 0.8, 0.99] as const;
const UP = [0, 0, 0.42, 0.86, 1] as const;
const DOWN_AT = [0, 1] as const;
const DOWN = [0.42, 0] as const;
const SIDE_AT = [0, 0.12, 0.42, 0.68, 1] as const;
const SIDE = [0.66, 0.66, 0.34, 0, 0] as const;
const FADE = { duration: 220, effect: "cross-dissolve" } as const;

/**
 * Le rivage : en thème clair seulement, le sombre de la scène rejoint la page par un long dégradé, sous ce qui la suit. En
 * sombre, la page a déjà la couleur du bas de l'image : rien. `before` : ce qui vient ensuite. Un bouton se pose sur le
 * dégradé ; un titre l'attend un peu plus bas, là où l'encre se lit.
 */
export const Shore = memo(function Shore({ before = "button" }: { before?: "button" | "text" }) {
  const { mode } = useSkin();
  if (mode === "dark") return null;
  return <SkinFade role="stage" at={SHORE_AT} alphas={SHORE} style={[st.shore, before === "text" && st.lower]} />;
});
const SHORE_AT = [0, 0.34, 0.68, 1] as const;
const SHORE = [1, 0.55, 0.16, 0] as const;

/** Les hauteurs d'une scène, comme dans la maquette : `hero` l'accueil, `page` une page à grande image, `film` une fiche, `poster` une fiche sans décor. */
export function useSceneHeight(kind: "hero" | "page" | "film" | "poster"): number {
  const { pad, width, height } = useKitSize();
  if (pad) return Math.round(height * { hero: 0.945, page: 0.74, film: 0.8, poster: 0.8 }[kind]);
  switch (kind) {
    case "hero": return Math.round(height - 98);
    case "page": return Math.round(Math.min(width * 1.28, height * 0.72));
    case "film": return Math.round(Math.min(width * 1.36, height * 0.68));
    case "poster": return Math.round(Math.min(width * 1.58, height * 0.76));
  }
}

const st = StyleSheet.create({
  top: { position: "absolute", left: 0, right: 0, top: 0, height: "17%" },
  content: { position: "absolute" },
  shore: { height: 130, marginBottom: -100 },
  lower: { marginBottom: -58 },
});
