import { memo, useState } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import { Image } from "expo-image";
import { Title } from "@/kit";

interface Props {
  title: string;
  /** Le logo du film ou de la série : son nom dans SA police, comme sur la fiche et dans le lecteur du bureau. */
  logo: string | null | undefined;
  size: "section" | "item";
  /** La hauteur de la ligne : celle du logo. */
  height: number;
  /** La largeur au plus, quand la place est plus large que ce qu'un logo doit prendre. */
  max?: number;
  style?: StyleProp<ViewStyle>;
}

/** Le nom de ce qu'on regarde, sur une ligne : son logo, ou son nom écrit tant que le logo n'est pas là, et s'il ne vient pas. */
export const TitleMark = memo(function TitleMark({ title, logo, size, height, max, style }: Props) {
  const [shown, setShown] = useState<string | null>(null);
  if (!logo) return <Title size={size} lines={1} style={style}>{title}</Title>;
  const here = shown === logo;
  return (
    <View accessible accessibilityRole="header" accessibilityLabel={title} style={[st.line, { height, maxWidth: max }, style]}>
      {here ? null : <Title size={size} lines={1}>{title}</Title>}
      <Image
        source={logo} recyclingKey={logo} contentFit="contain" contentPosition="left" transition={160} accessible={false}
        onLoad={() => setShown(logo)} onError={() => setShown(null)} style={[StyleSheet.absoluteFill, here ? null : st.hidden]}
      />
    </View>
  );
});

const st = StyleSheet.create({
  line: { justifyContent: "center" },
  hidden: { opacity: 0 },
});
