import { forwardRef, memo, useCallback, useState, type ReactNode } from "react";
import { StyleSheet, View, type LayoutChangeEvent, type StyleProp, type ViewStyle } from "react-native";
import Animated from "react-native-reanimated";
import { Image, type ImageSource } from "expo-image";

import { Icon, type IconName } from "../icons/Icon";
import { GiantTitle } from "../text/Title";
import { useSkin } from "../theme";
import { withOrigin } from "./origin";

export type PictureShape = "poster" | "wide" | "square";
const RATIO: Record<PictureShape, number> = { poster: 2 / 3, wide: 16 / 9, square: 1 };

/** Une adresse, la source d'`expo-image` (en-têtes, clé de cache), ou une image de l'app (`require`). */
export type PictureSource = string | number | ImageSource;

/** Ce qui distingue une image d'une autre ; vide : il n'y en a pas. */
export function pictureKey(source: PictureSource | null | undefined): string {
  if (typeof source === "number") return `#${source}`;
  return (typeof source === "string" ? source : source?.uri) ?? "";
}

export interface PictureProps {
  /** Absente : le nom prend la place de l'image. */
  source?: PictureSource | null;
  shape?: PictureShape;
  radius?: number;
  /** Ce qui s'écrit quand l'image manque ou ne vient pas : jamais un rectangle vide ni un nom qui manque. */
  name?: string;
  /** L'icône de repli, sans nom à écrire ; `null` : rien, la carte dit déjà le nom dessous. */
  icon?: IconName | null;
  /** Où regarder dans l'image, en parts (0 à 1) : le visage reste dans le cadre. */
  focus?: { x: number; y: number };
  /** Sa couleur, quand on la connaît : elle tient la place de l'image le temps qu'elle vienne. */
  tone?: string;
  /** Au-dessus de l'image : note, avancement, bouton. */
  children?: ReactNode;
  /** De quoi cette image est l'affiche (`media:<id>`) : l'écran qu'elle ouvre part d'elle, et y revient. */
  origin?: string;
  /** Les images au-dessus du pli d'abord. */
  priority?: "low" | "normal" | "high";
  style?: StyleProp<ViewStyle>;
}

const percent = (part: number) => `${Math.round(part * 100)}%` as const;

/**
 * Une image de l'app : sa place réservée, un fondu court à l'arrivée, un repli qui dit son nom. La référence est celle
 * du CADRE : c'est lui qui part vers la fiche et qui en revient.
 */
export const Picture = memo(forwardRef<View, PictureProps>(function Picture(
  { source, shape = "poster", radius = 12, name, icon, focus, tone, children, origin, priority = "normal", style }, ref,
) {
  const { styles, mode } = useSkin();
  const uri = pictureKey(source);
  // Une image qui a échoué ne se redemande que si son adresse change.
  const [broken, setBroken] = useState<string | undefined>();
  const fail = useCallback(() => setBroken(uri), [uri]);
  const missing = !uri || broken === uri;
  return withOrigin(origin, missing ? null : source, radius, style, (own) => (
    <Animated.View ref={ref} collapsable={false} style={[st.frame, { aspectRatio: RATIO[shape], borderRadius: radius }, own, styles.fill.bg2]}>
      {tone && !missing ? <View style={[StyleSheet.absoluteFill, { backgroundColor: tone }]} /> : null}
      {missing ? (
        <NoPicture name={name} icon={icon} lines={shape === "poster" ? 4 : 2} />
      ) : (
        <Image
          source={source}
          recyclingKey={uri}
          style={StyleSheet.absoluteFill}
          contentFit="cover"
          contentPosition={focus ? { left: percent(focus.x), top: percent(focus.y) } : undefined}
          transition={FADE}
          priority={priority}
          onError={fail}
          accessible={false}
        />
      )}
      {/* Une affiche blanche se perd sur une page claire : un filet d'un pixel, à l'encre, invisible sur une image sombre. */}
      {mode === "light" ? <Animated.View pointerEvents="none" style={[st.hairline, { borderRadius: radius }, styles.edge.line]} /> : null}
      {children}
    </Animated.View>
  ));
}));

/** Le nom, ajusté au cadre sans couper un mot. Seule une image absente se mesure. */
function NoPicture({ name, icon = "image_square-regular", lines }: { name?: string; icon?: IconName | null; lines: number }) {
  const [width, setWidth] = useState(0);
  const measure = useCallback((event: LayoutChangeEvent) => setWidth(event.nativeEvent.layout.width - 16), []);
  return (
    <View style={st.fallback} onLayout={name ? measure : undefined}>
      {!name ? (icon ? <Icon name={icon} size={28} tone="ink3" /> : null)
        : width > 0 ? <GiantTitle size="caption" tone="ink2" center lines={lines} width={width}>{name}</GiantTitle> : null}
    </View>
  );
}

const FADE = { duration: 180, effect: "cross-dissolve" } as const;

const st = StyleSheet.create({
  frame: { overflow: "hidden" },
  hairline: { ...StyleSheet.absoluteFillObject, borderWidth: StyleSheet.hairlineWidth },
  fallback: { flex: 1, alignItems: "center", justifyContent: "center", padding: 8 },
});
