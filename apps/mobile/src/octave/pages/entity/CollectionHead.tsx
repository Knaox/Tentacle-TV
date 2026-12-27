/**
 * Octave mobile — la tête d'une collection (album, playlist, ambiance, titres likés) : l'image, le nom en grand, une ligne qui le
 * précise, puis Lecture et les gestes. Au téléphone l'image reste mesurée : les titres se voient dès l'ouverture, et « Lecture »
 * tombe sous le pouce. Sur tablette elle se met à côté du texte. Tirée vers le bas, elle grandit.
 */
import { memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { Extrapolation, interpolate, useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Button, GiantTitle, RoundButton, Txt, useContentWidth, useKitSize, useSkin } from "@/kit";
import { useOpeningImage } from "@/kit/navigation/ArrivingArt";
import { Artwork } from "../ui/Artwork";

interface CollectionHeadProps {
  title: string;
  /** L'image, à la taille donnée ; absente (un artiste) : le nom suffit. */
  art?: (size: number) => ReactNode;
  meta?: ReactNode;
  canPlay: boolean;
  onPlay: () => void;
  onShuffle: () => void;
  scrollY: SharedValue<number>;
  /** Après Aléatoire : garder, aimer, « ⋯ ». */
  children?: ReactNode;
}

/** Une pochette qui flotte : large, et teintée en clair, où une ombre noire salirait la page. */
const SHADOW = { dark: "0px 30px 56px -28px rgba(0, 0, 0, 0.85)", light: "0px 26px 48px -26px rgba(36, 29, 51, 0.4)" } as const;
export const HEAD_RADIUS = 22;

export const CollectionHead = memo(function CollectionHead({ title, art, meta, canPlay, onPlay, onShuffle, scrollY, children }: CollectionHeadProps) {
  const { t } = useTranslation("music");
  const { mode } = useSkin();
  const { pad, wide, height } = useKitSize();
  const width = useContentWidth();
  const size = pad ? (wide ? 270 : 220) : Math.min(240, Math.round(width * 0.6), Math.round(height * 0.27));
  const grow = useAnimatedStyle(() => ({ transform: [{ scale: interpolate(scrollY.value, [-180, 0], [1.16, 1], Extrapolation.CLAMP) }] }));
  const beside = pad && art !== undefined;
  return (
    <View style={beside ? st.beside : null}>
      {art ? <Animated.View style={[st.art, { width: size, height: size, borderRadius: HEAD_RADIUS, boxShadow: SHADOW[mode] }, beside ? st.alongside : st.above, grow]}>{art(size)}</Animated.View> : null}
      <View style={beside ? st.words : null}>
        <GiantTitle size="film" max={pad ? 74 : 58} lines={art ? 2 : 3} width={beside ? width - size - 36 : undefined}>{title}</GiantTitle>
        <View style={st.meta}>{meta}</View>
        <View style={st.actions}>
          <Button kind="action" icon="play-fill" disabled={!canPlay} onPress={onPlay} style={pad ? st.playPad : st.play}>{t("common.playAll")}</Button>
          <RoundButton icon="shuffle-regular" label={t("common.shuffle")} disabled={!canPlay} onPress={onShuffle} />
          {children}
        </View>
      </View>
    </View>
  );
});

/** L'image d'un album ou d'un titre : celle d'où l'on vient tient la place le temps que la grande arrive. */
export function HeadArtwork({ url, size, round }: { url: string | null; size: number; round?: boolean }) {
  return <Artwork url={url} size={size} round={round} radius={HEAD_RADIUS} kind={round ? "artist" : "album"} opening={useOpeningImage()} />;
}

/** Une ligne de précisions : des morceaux séparés d'un point médian. */
export function MetaLine({ parts }: { parts: readonly (string | null | undefined | false)[] }) {
  return <Txt kind="meta" tone="ink2">{parts.filter(Boolean).join(" · ")}</Txt>;
}

const st = StyleSheet.create({
  beside: { flexDirection: "row", alignItems: "flex-end", gap: 36, paddingTop: 6, marginBottom: 10 },
  words: { flex: 1, minWidth: 0 },
  art: { transformOrigin: "bottom" },
  // Son bas est celui des boutons, et la première ligne respire dessous.
  alongside: { marginBottom: 18 },
  above: { alignSelf: "center", marginTop: 2, marginBottom: 20 },
  meta: { marginTop: 10, marginBottom: 16, gap: 6, minHeight: 21 },
  actions: { flexDirection: "row", alignItems: "center", gap: 10, marginBottom: 18 },
  play: { flexGrow: 1, flexShrink: 1 },
  playPad: { minWidth: 160 },
});
