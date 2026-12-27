import { memo, useCallback, useMemo, useState, type ReactNode } from "react";
import { StyleSheet, View, type LayoutChangeEvent, type StyleProp, type ViewStyle } from "react-native";
import { Image } from "expo-image";
import Animated from "react-native-reanimated";

import { DarkSkin, useGutters, useKitSize, useSkin, type SkinMode } from "../theme";
// Le fichier, pas `../navigation` : la navigation se dessine avec le kit, son index ferait un cercle.
import { ArrivingArt, ArtInPlace, OpeningArt } from "../navigation/ArrivingArt";
import { withOrigin } from "./origin";
import type { PictureProps, PictureSource } from "./Picture";
import { SkinFade } from "./SkinGradient";

export interface SceneProps {
  /** Le décor. Tant qu'il n'est pas affiché, l'image d'où l'on vient tient sa place, floutée (`ArrivingArt`). */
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
  /** On ne sait pas encore s'il y a un décor : l'image d'où l'on vient tient sa place, et celle qui a grandi reste dessus. */
  waiting?: boolean;
  /** L'espace sous le contenu. */
  bottom?: number;
  /** De combien l'image monte derrière un texte haut placé : un visage reste au-dessus du titre. Elle grandit d'autant, rien ne se découvre. */
  lift?: number;
  style?: StyleProp<ViewStyle>;
}

/**
 * LA SCÈNE : l'image prend tout, le titre s'y pose. En sombre, elle finit à la couleur de la page. En clair, son bas garde
 * la couleur du FILM au lieu de virer au noir, et la page commence dessous, en nappe (`PageBelow`) : ni voile blanc sur
 * l'image, ni fondu du sombre au clair.
 */
export const Scene = memo(function Scene({ picture, focus, height, children, art, artStyle, origin, waiting, bottom, lift = 0, style }: SceneProps) {
  const { left, right } = useGutters();
  const { pad } = useKitSize();
  const { page } = useSkin();
  const foot = bottom ?? (pad ? 26 : 18);
  const [text, setText] = useState(0);
  const measure = useCallback((event: LayoutChangeEvent) => setText(Math.round(event.nativeEvent.layout.height)), []);
  const veil = useMemo(() => (page === "light" && text > 0 ? veilUnder(text, foot, height) : VEIL[page]), [page, text, foot, height]);
  return (
    <DarkSkin>
      <SceneGround height={height} style={style}>
        <Animated.View style={[StyleSheet.absoluteFill, lift ? { top: -lift } : null, artStyle]}>
          {art ? <ArtInPlace>{art}</ArtInPlace> : picture ? withOrigin(origin, picture, 0, StyleSheet.absoluteFill, () => (
            <ArrivingArt>
              {(onDisplay) => (
                <Image
                  source={picture} style={StyleSheet.absoluteFill} contentFit="cover" priority="high" transition={FADE} accessible={false} onDisplay={onDisplay}
                  contentPosition={focus ? { left: `${Math.round(focus.x * 100)}%`, top: `${Math.round(focus.y * 100)}%` } : undefined}
                />
              )}
            </ArrivingArt>
          )) : <OpeningArt final={!waiting} />}
        </Animated.View>
        <SkinFade role="stage" {...veil.up} style={StyleSheet.absoluteFill} />
        <SkinFade role="stage" {...veil.down} style={st.top} />
        {/* Sur tablette, le texte vit à gauche : l'ombre vient aussi de ce côté. */}
        {pad ? <SkinFade role="stage" horizontal at={SIDE_AT} alphas={SIDE} style={StyleSheet.absoluteFill} /> : null}
        <View pointerEvents="box-none" onLayout={page === "light" ? measure : undefined} style={[st.content, { left, right, bottom: foot }]}>{children}</View>
      </SceneGround>
    </DarkSkin>
  );
});

function SceneGround({ height, style, children }: { height: number; style?: StyleProp<ViewStyle>; children: ReactNode }) {
  const { styles } = useSkin();
  return <Animated.View style={[{ height, overflow: "hidden" }, style, styles.fill.stage]}>{children}</Animated.View>;
}

/** Un voile : la couleur du bas de scène, plus ou moins posée sur l'image. */
interface Veil {
  at: readonly [number, number, ...number[]];
  alphas: readonly [number, number, ...number[]];
}

interface Veils {
  up: Veil;
  down: Veil;
}

/**
 * Ce qui assoit le texte sur l'image. En sombre, les arrêts de la maquette : plein en bas, plus rien aux deux tiers. En
 * clair, le voile porte la couleur du film : il part d'une hauteur moyenne, puis suit le texte dès qu'on sait sa hauteur.
 */
const VEIL: Record<SkinMode, Veils> = {
  dark: {
    up: { at: [0, 0.32, 0.56, 0.8, 0.99], alphas: [0, 0, 0.42, 0.86, 1] },
    down: { at: [0, 1], alphas: [0.42, 0] },
  },
  light: {
    up: { at: [0, 0.2, 0.32, 0.44, 0.56, 0.68, 0.82, 0.98], alphas: [0, 0, 0.13, 0.4, 0.66, 0.84, 0.95, 1] },
    down: { at: [0, 0.35, 0.7, 1], alphas: [0.6, 0.46, 0.18, 0] },
  },
};
/** Au-dessus du texte, en points : le voile y naît, sans bord visible. */
const RISE = 120;
/**
 * Le voile d'une scène claire, à la mesure de ce qu'elle porte : un titre d'une ligne laisse l'image entière au-dessus de lui,
 * un titre de deux lignes a son contraste jusqu'en haut. 56 % sous la première ligne : un blanc pur dessous tient encore 3:1.
 */
function veilUnder(text: number, foot: number, height: number): Veils {
  const top = Math.max(0, height - foot - text);
  const start = Math.max(0, top - RISE);
  const spot = (y: number) => Math.min(1, Math.max(0, y / height));
  // Sous le texte, la place d'une rangée (« Là où vous en étiez ») : l'image n'y perce plus, même blanche au bord franc.
  const at = [0, start, start + (top - start) * 0.45, top, top + text * 0.5, top + text * 0.85, height - foot, height].map(spot);
  return { up: { at: at as unknown as Veil["at"], alphas: [0, 0, 0.2, 0.56, 0.74, 0.88, 0.975, 1] }, down: VEIL.light.down };
}

const SIDE_AT = [0, 0.12, 0.42, 0.68, 1] as const;
const SIDE = [0.66, 0.66, 0.34, 0, 0] as const;
const FADE = { duration: 220, effect: "cross-dissolve" } as const;

/** Les hauteurs d'une scène, comme dans la maquette : `hero` l'accueil, `page` une page à grande image, `film` une fiche, `poster` une fiche sans décor. */
export function useSceneHeight(kind: "hero" | "page" | "film" | "poster"): number {
  const { pad, width, height } = useKitSize();
  if (pad) return Math.round(height * { hero: 0.945, page: 0.74, film: 0.8, poster: 0.8 }[kind]);
  switch (kind) {
    // Le titre de la première rangée paraît au-dessus de la barre : on voit que la page continue. Un petit écran garde de quoi
    // poser l'image, le nom, « Reprendre » et « Là où vous en étiez » sans qu'ils se touchent.
    case "hero": return Math.round(Math.max(height - 146, 560));
    case "page": return Math.round(Math.min(width * 1.28, height * 0.72));
    case "film": return Math.round(Math.min(width * 1.36, height * 0.68));
    case "poster": return Math.round(Math.min(width * 1.58, height * 0.76));
  }
}

const st = StyleSheet.create({
  top: { position: "absolute", left: 0, right: 0, top: 0, height: "17%" },
  content: { position: "absolute" },
});
