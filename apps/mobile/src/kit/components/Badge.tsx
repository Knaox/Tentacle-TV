import { memo } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import Animated from "react-native-reanimated";

import { Icon, type IconName } from "../icons/Icon";
import { Txt } from "../text/Txt";
import { useSkin, type FillRole, type TextRole } from "../theme";

export type TagTone = "plain" | "key" | "ok" | "warn" | "bad";

const TAG: Record<TagTone, { fill: FillRole; text: TextRole }> = {
  plain: { fill: "fill2", text: "ink2" },
  key: { fill: "soft", text: "key" },
  ok: { fill: "okBg", text: "ok" },
  warn: { fill: "warnBg", text: "warn" },
  bad: { fill: "badBg", text: "bad" },
};

export interface TagProps {
  /** Vide : le signe seul, là où la place manque ; la zone touchée porte alors le mot (`label`). */
  children: string;
  tone?: TagTone;
  icon?: IconName;
  style?: StyleProp<ViewStyle>;
}

/** Une étiquette : un état, une qualité, « Compte ». Jamais la couleur seule : le mot le dit. */
export const Tag = memo(function Tag({ children, tone = "plain", icon, style }: TagProps) {
  const { styles } = useSkin();
  const { fill, text } = TAG[tone];
  return (
    <Animated.View key={tone} style={[st.tag, style, styles.fill[fill]]}>
      {icon ? <Icon name={icon} size={children ? 12 : 16} tone={text} /> : null}
      {children ? <Txt kind="tag" tone={text} num lines={1} style={st.tagText}>{children}</Txt> : null}
    </Animated.View>
  );
});

/** Un nombre à voir (3 demandes). Au-delà de 99 : « 99+ ». */
export const CountBadge = memo(function CountBadge({ count, style }: { count: number; style?: StyleProp<ViewStyle> }) {
  const { styles } = useSkin();
  if (count <= 0) return null;
  const text = count > 99 ? "99+" : String(count);
  // Sa largeur se dit : posée dans un coin trop étroit, elle se serrait, « 12 » passait à la ligne et on lisait « 1 ».
  return (
    <Animated.View style={[st.count, { width: 12 + 8 * text.length }, style, styles.fill.key]}>
      <Txt kind="tag" tone="onKey" num lines={1} maxFontSizeMultiplier={1}>{text}</Txt>
    </Animated.View>
  );
});

/** Un point : du neuf, sans nombre. */
export const Dot = memo(function Dot({ style }: { style?: StyleProp<ViewStyle> }) {
  const { styles } = useSkin();
  return <Animated.View style={[st.dot, style, styles.fill.key]} />;
});

/** L'or d'une note posée SUR une image. Ailleurs, l'encre `star` : sur une page claire, cet or-là ne se voit pas (1,15:1). */
export const STAR = "#ffd166";

/** Une note de spectateurs, dans une ligne de précisions. `value` arrive écrite (« 7,6 »). */
export const Star = memo(function Star({ value }: { value: string }) {
  return (
    <View style={st.star}>
      <Icon name="star-fill" size={13} tone="star" />
      <Txt kind="metaStrong" num>{value}</Txt>
    </View>
  );
});

/** Ce qui se pose SUR une affiche : la note, « Vu ». Toujours sombre et blanc. `raised` : au-dessus d'une progression. */
export const PictureTag = memo(function PictureTag({ children, star, raised }: { children: string; star?: boolean; raised?: boolean }) {
  const { styles } = useSkin();
  return (
    <Animated.View style={[st.onPicture, st.note, raised && st.raised, styles.fill.badge]}>
      {star ? <Icon name="star-fill" size={10} color={STAR} /> : null}
      <Txt kind="tag" color="#ffffff" num maxFontSizeMultiplier={1.1}>{children}</Txt>
    </Animated.View>
  );
});

export const SeenMark = memo(function SeenMark() {
  const { styles } = useSkin();
  return <Animated.View style={[st.onPicture, st.seen, styles.fill.badge]}><Icon name="check-bold" size={11} color="#ffffff" /></Animated.View>;
});

const st = StyleSheet.create({
  tag: { flexDirection: "row", alignItems: "center", gap: 5, alignSelf: "flex-start", flexShrink: 1, maxWidth: "100%", paddingHorizontal: 8, paddingVertical: 3, borderRadius: 7 },
  tagText: { flexShrink: 1 },
  count: { height: 20, borderRadius: 10, alignItems: "center", justifyContent: "center" },
  dot: { width: 10, height: 10, borderRadius: 5 },
  star: { flexDirection: "row", alignItems: "center", gap: 4 },
  onPicture: { position: "absolute" },
  note: { left: 7, bottom: 7, flexDirection: "row", alignItems: "center", gap: 4, paddingHorizontal: 7, paddingVertical: 2, borderRadius: 8 },
  raised: { bottom: 18 },
  seen: { right: 7, top: 7, width: 24, height: 24, borderRadius: 12, alignItems: "center", justifyContent: "center" },
});
