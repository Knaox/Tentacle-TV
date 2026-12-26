import { forwardRef, memo, useCallback, useState, type ReactNode } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import Animated from "react-native-reanimated";
import { Image, type ImageSource } from "expo-image";

import { Icon, type IconName } from "../icons/Icon";
import { Title } from "../text/Title";
import { useSkin } from "../theme";

export type PictureShape = "poster" | "wide" | "square";
const RATIO: Record<PictureShape, number> = { poster: 2 / 3, wide: 16 / 9, square: 1 };

export interface PictureProps {
  /** L'adresse, ou la source d'`expo-image` (en-têtes, clé de cache). Absente : le nom prend la place de l'image. */
  source?: string | ImageSource | null;
  shape?: PictureShape;
  radius?: number;
  /** Ce qui s'écrit quand l'image manque ou ne vient pas : jamais un rectangle vide ni un nom qui manque. */
  name?: string;
  /** L'icône de repli, sans nom à écrire. */
  icon?: IconName;
  /** Où regarder dans l'image, en parts (0 à 1) : le visage reste dans le cadre. */
  focus?: { x: number; y: number };
  /** Au-dessus de l'image : note, avancement, bouton. */
  children?: ReactNode;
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
  { source, shape = "poster", radius = 12, name, icon, focus, children, priority = "normal", style }, ref,
) {
  const { styles } = useSkin();
  const uri = typeof source === "string" ? source : source?.uri;
  // Une image qui a échoué ne se redemande que si son adresse change.
  const [broken, setBroken] = useState<string | undefined>();
  const fail = useCallback(() => setBroken(uri), [uri]);
  const missing = !uri || broken === uri;
  return (
    <Animated.View ref={ref} collapsable={false} style={[st.frame, { aspectRatio: RATIO[shape], borderRadius: radius }, style, styles.fill.bg2]}>
      {missing ? (
        <View style={st.fallback}>
          {name ? <Title size="item" tone="ink2" center lines={shape === "poster" ? 5 : 2}>{name}</Title> : <Icon name={icon ?? "image_square-regular"} size={28} tone="ink3" />}
        </View>
      ) : (
        <Image
          source={source as string | ImageSource}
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
      {children}
    </Animated.View>
  );
}));

const FADE = { duration: 180, effect: "cross-dissolve" } as const;

const st = StyleSheet.create({
  frame: { overflow: "hidden" },
  fallback: { flex: 1, alignItems: "center", justifyContent: "center", padding: 10 },
});
