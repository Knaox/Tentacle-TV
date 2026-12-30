import { memo, type ReactNode } from "react";
import { Image, StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { FOCUS_INK_SOFT } from "@tentacle-tv/theme";
import { ProgressBar } from "../../controls/ProgressBar";
import { FocusTarget } from "../../focus/FocusTarget";
import { useFocusProgress } from "../../focus/useFocusProgress";
import type { MetaItem } from "../../hero/MetaLine";
import { Icon } from "../../icons/Icon";
import { BRAND_SKIN } from "../../skin/skin";
import { SkinProvider, useSkin } from "../../skin/SkinProvider";
import { fitTitle } from "../../text/fitTitle";
import { colors, fonts, text } from "../../theme/tokens";
import { PersonPortrait } from "./PersonPortrait";
import type { SearchTopModel } from "./searchViewModel";

/**
 * Le meilleur résultat, en tête des résultats : une grande ligne (« Mue TV »,
 * `.ln.top`) dans la couleur du titre, qu'un seul appui ouvre. Un titre y
 * montre son affiche, son nom, sa ligne d'identité et POURQUOI il répond
 * (« Avec Keira Knightley ») ; une personne, son portrait et ce qu'elle
 * représente ici — l'appui mène à sa filmographie.
 *
 * Au focus : la ligne devient blanche, encre noire ; l'image ne bouge pas.
 * Clé : `top`.
 */

const POSTER = { width: 200, height: 300 } as const;
const PORTRAIT = 220;
const PAD = 26;
const GAP = 34;
/** La hauteur de la ligne : le chargement en garde la place. */
export const TOP_HIT_HEIGHT = POSTER.height + PAD * 2;
const TITLE_MAX = 62;

interface Ink {
  title: string;
  body: string;
  soft: string;
  accent: string;
}

/** « Film · 2008 · 2 h 32 · ★ 8,5 » : une phrase, sans les pastilles. */
function metaText(items: MetaItem[]): string {
  return items
    .map((item) => (typeof item === "string" ? item : "rating" in item ? `★ ${item.rating}` : null))
    .filter((part): part is string => part !== null)
    .join(" · ");
}

function Words({ top, label, width, ink }: { top: SearchTopModel; label: string; width: number; ink: Ink }) {
  const title = top.kind === "title" ? top.title : top.name;
  const size = Math.max(38, fitTitle(title, TITLE_MAX, width));
  return (
    <View style={styles.words}>
      <Text style={[text.small, { color: ink.soft }]} numberOfLines={1}>{label}</Text>
      <Text style={[styles.title, { fontSize: size, lineHeight: Math.round(size * 1.1), color: ink.title }]} numberOfLines={2}>{title}</Text>
      <Text style={[text.body, { color: ink.body }]} numberOfLines={1}>{top.kind === "title" ? metaText(top.meta) : top.detail}</Text>
      {top.kind === "title" ? (
        top.reason ? <Text style={[styles.reason, { color: ink.accent }]} numberOfLines={1}>{top.reason}</Text> : null
      ) : (
        <View style={styles.action}>
          <Text style={[styles.reason, { color: ink.accent }]} numberOfLines={1}>{top.action}</Text>
          <Icon name="chevronRight" size={26} color={ink.accent} />
        </View>
      )}
    </View>
  );
}

function Picture({ top }: { top: SearchTopModel }) {
  const { bg3 } = useSkin();
  if (top.kind === "person") return <PersonPortrait uri={top.imageUri} initials={top.initials} size={PORTRAIT} />;
  return (
    <View style={[styles.poster, { backgroundColor: bg3 }]}>
      {top.posterUri ? <Image source={{ uri: top.posterUri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} /> : null}
      {top.progress !== undefined && top.progress > 0.01 ? (
        <View style={styles.progress}>
          <ProgressBar value={top.progress} />
        </View>
      ) : null}
    </View>
  );
}

const ON_WHITE: Ink = { title: colors.ctaFg, body: FOCUS_INK_SOFT, soft: FOCUS_INK_SOFT, accent: colors.accentDeep };

function Body({ top, label, width, focused }: { top: SearchTopModel; label: string; width: number; focused: boolean }) {
  const skin = useSkin();
  const p = useFocusProgress(focused);
  const rest = useAnimatedStyle(() => ({ opacity: 1 - p.value }));
  const lit = useAnimatedStyle(() => ({ opacity: p.value }));
  const left = PAD + (top.kind === "person" ? PORTRAIT : POSTER.width) + GAP;
  const words = { top, label, width: width - left - PAD };
  const frame = [styles.wordsFrame, { left }];
  return (
    <View style={[styles.line, { width, backgroundColor: skin.bg2 }]}>
      <Animated.View style={[StyleSheet.absoluteFill, styles.white, lit]} />
      <Picture top={top} />
      <Animated.View style={[frame, rest]}>
        <Words {...words} ink={{ title: skin.ink, body: skin.ink2, soft: skin.ink3, accent: skin.key }} />
      </Animated.View>
      <Animated.View style={[frame, lit]}>
        <Words {...words} ink={ON_WHITE} />
      </Animated.View>
    </View>
  );
}

export const SearchTopHit = memo(function SearchTopHit({
  top,
  label,
  width,
  onPress,
  onFocusChange,
}: {
  top: SearchTopModel;
  /** « Meilleur résultat ». */
  label: string;
  width: number;
  onPress?: () => void;
  onFocusChange?: (focused: boolean) => void;
}) {
  const target = (
    <FocusTarget
      focusKey="top"
      form="row"
      onPress={onPress}
      onFocusChange={onFocusChange}
      accessibilityLabel={top.kind === "title" ? top.title : top.name}
    >
      {(focused) => <Body top={top} label={label} width={width} focused={focused} />}
    </FocusTarget>
  );
  return <SearchTopSkin top={top}>{target}</SearchTopSkin>;
});

/** La peau du titre quand on la connaît ; sinon celle de la page. Toujours le même arbre : le focus ne tombe pas
 *  quand un titre sans empreinte prend la place d'un titre qui en a une. */
function SearchTopSkin({ top, children }: { top: SearchTopModel; children: ReactNode }) {
  return <SkinProvider skin={(top.kind === "title" ? top.skin : undefined) ?? BRAND_SKIN}>{children}</SkinProvider>;
}

const styles = StyleSheet.create({
  line: { minHeight: TOP_HIT_HEIGHT, flexDirection: "row", alignItems: "center", paddingLeft: PAD, borderRadius: 26, overflow: "hidden" },
  white: { backgroundColor: colors.ctaBg },
  poster: { ...POSTER, borderRadius: 16, overflow: "hidden" },
  progress: { position: "absolute", left: 14, right: 14, bottom: 14 },
  wordsFrame: { position: "absolute", top: PAD, bottom: PAD, right: PAD, justifyContent: "center" },
  words: { gap: 12 },
  title: { ...fonts.displayMid },
  reason: { ...fonts.text[650], fontSize: 26, flexShrink: 1 },
  action: { flexDirection: "row", alignItems: "center", gap: 6 },
});
