import { memo, useCallback, useState } from "react";
import { View, type StyleProp, type ViewStyle } from "react-native";
import { Image, type ImageLoadEventData, type ImageSource } from "expo-image";

import { useContentWidth, useKitSize } from "../theme";
import { logoSize } from "../components/measures";
import { GiantTitle } from "./Title";
import { Txt } from "./Txt";

export interface FilmTitleProps {
  title: string;
  /** Le logo du titre, quand Jellyfin l'a : il remplace le titre écrit. */
  logo?: string | ImageSource | null;
  max?: number;
  lines?: number;
  width?: number;
  center?: boolean;
  style?: StyleProp<ViewStyle>;
}

/** Une boîte qui convient aux logos larges comme aux carrés : même poids à l'œil qu'un titre écrit. */
const LOGO = { width: 300, height: 118 };

/**
 * Le temps de connaître ses proportions, le logo se charge dans une petite boîte invisible. Pas dans un point : Android le
 * ramène à la taille de sa boîte, et un logo large y tombait à zéro pixel de haut, donc ne s'ouvrait jamais.
 */
const MEASURING = { position: "absolute", width: 48, height: 48, opacity: 0 } as const;

/**
 * Le titre d'un film : son logo, ou son nom en géant. Le nom reste tant que le logo n'est pas arrivé, et revient s'il ne
 * vient pas : jamais un trou à la place du titre.
 */
export const FilmTitle = memo(function FilmTitle({ title, logo, max, lines, width, center, style }: FilmTitleProps) {
  const { unit, pad } = useKitSize();
  const content = useContentWidth();
  const uri = typeof logo === "string" ? logo : logo?.uri;
  const [natural, setNatural] = useState<{ uri?: string; width: number; height: number } | null>(null);
  const loaded = useCallback((event: ImageLoadEventData) => setNatural({ uri, width: event.source.width, height: event.source.height }), [uri]);
  const failed = useCallback(() => setNatural(null), []);
  const box = { width: Math.min(width ?? content, content, LOGO.width * unit * (pad ? 1.1 : 1)), height: LOGO.height * unit };
  const size = uri && natural?.uri === uri ? logoSize(natural, box) : null;
  return (
    <View style={[center && { alignItems: "center" }, style]}>
      {size ? null : <GiantTitle size="film" max={max} lines={lines} width={width} center={center}>{title}</GiantTitle>}
      {uri ? (
        <Image
          source={logo as string | ImageSource}
          accessible={!!size} accessibilityRole="header" accessibilityLabel={title}
          contentFit="contain" transition={size ? 160 : 0} onLoad={loaded} onError={failed}
          style={size ?? MEASURING}
        />
      ) : null}
    </View>
  );
});

/** Les précisions d'un film, sur une ligne qui se replie : « 2012  12 min  Science-fiction ». Les vides disparaissent. */
export const Meta = memo(function Meta({ items, strong, children, style }: { items: readonly (string | null | undefined)[]; strong?: string; children?: React.ReactNode; style?: StyleProp<ViewStyle> }) {
  return (
    <View style={[{ flexDirection: "row", flexWrap: "wrap", alignItems: "center", columnGap: 11, rowGap: 5 }, style]}>
      {strong ? <Txt kind="metaStrong" num>{strong}</Txt> : null}
      {items.filter(Boolean).map((item) => <Txt key={item} kind="meta" tone="ink2" num>{item}</Txt>)}
      {children}
    </View>
  );
});
