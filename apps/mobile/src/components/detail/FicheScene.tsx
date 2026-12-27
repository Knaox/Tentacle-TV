import { memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { Image } from "expo-image";
import { useRouter } from "expo-router";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import type { LibraryFicheView } from "@tentacle-tv/core/generated/LibraryFicheView";
import { FilmTitle, Icon, Meta, Picture, Press, Scene, Star, Tag, Txt, useContentWidth, useKitSize, useSceneHeight } from "@/kit";
import { useOwnPage } from "@/kit/shell/pageUnder";
import { lengthText, ratingText } from "@/title/titleWords";

interface FicheSceneProps {
  view: LibraryFicheView;
  /** Ce que la tablette pose dans l'image : le résumé, les gestes. */
  children?: ReactNode;
  /** Toucher l'image ouvre la galerie. */
  onOpenImages?: () => void;
}

/** Ce que l'image parcourt pendant que la page défile, en parts : elle reste un peu en arrière. */
const PARALLAX = 0.28;
/** La part d'une scène que garde un titre sans image ; sur tablette, le résumé et les gestes y tiennent toujours. */
const BARE = 0.62;
const BARE_PAD = 540;

/**
 * LE HAUT D'UNE FICHE. Un décor : il prend tout, le titre s'y pose. Sans décor : l'affiche elle-même, floue en fond et
 * nette devant (au centre sur téléphone, à droite sur tablette). Sans affiche non plus : la couleur de la scène, et le nom.
 */
export const FicheScene = memo(function FicheScene({ view, children, onOpenImages }: FicheSceneProps) {
  const { t, i18n } = useTranslation("titleMobile");
  const { pad, wide, width, unit } = useKitSize();
  // Un épisode dont la série n'a pas de décor : sa propre image, couchée. Elle donnait déjà ses couleurs, sans se montrer.
  const backdrop = view.backdropUrl ?? (view.posterWide ? view.posterUrl : null);
  const solo = backdrop === null;
  const poster = solo ? view.posterUrl : null;
  const height = useFicheHeight(solo ? (poster ? "poster" : "bare") : "film");
  const top = useSafeAreaInsets().top;
  const { scrollY } = useOwnPage();
  const drift = useAnimatedStyle(() => ({ transform: [{ translateY: Math.max(0, scrollY.value) * PARALLAX }] }), [scrollY]);
  // Sur tablette, l'affiche tient la droite : le titre et les gestes gardent la gauche.
  const posterWidth = pad ? Math.min(width * (wide ? 0.29 : 0.32), 330) : (height * 0.45) / 1.5;
  const room = useContentWidth();
  const words = pad && poster ? { maxWidth: room - posterWidth - 40 } : null;
  const long = view.name.length > 17;
  return (
    <Scene picture={backdrop} art={poster ? <BlurredPoster uri={poster} /> : undefined} artStyle={drift} height={height} bottom={pad ? 26 : 10}>
      {onOpenImages && !solo ? <Press label={t("images")} scale={1} onPress={onOpenImages} style={[st.reach, { height }]} /> : null}
      {poster ? (
        <Picture
          source={poster} radius={16} name={view.name}
          style={[pad ? [st.aside, { width: posterWidth }] : st.front, { width: posterWidth }, !pad && { marginBottom: Math.max(18, top * 0.4) }]}
        />
      ) : null}
      <View pointerEvents="box-none" style={words}>
        {view.seriesName && view.seriesId ? <SeriesLink id={view.seriesId} name={view.seriesName} /> : null}
        <FilmTitle title={view.name} logo={view.kind === "Episode" ? null : view.logoUrl} max={pad ? 116 : 104} lines={pad && !solo && !long ? 1 : 2} width={words?.maxWidth ?? (pad ? 760 : undefined)} />
        <Meta items={factsOf(view, t)} style={{ marginTop: 12 * Math.min(1.1, unit) }}>
          {view.communityRating ? <Star value={ratingText(view.communityRating, i18n.language)} /> : null}
          {view.meta.chips.map((chip) => <Tag key={chip.text}>{chip.text}</Tag>)}
        </Meta>
        {children}
      </View>
    </Scene>
  );
});

/** Sans aucune image, une scène entière serait un grand vide : elle ne prend que ce que demandent le nom et les gestes. */
function useFicheHeight(kind: "film" | "poster" | "bare"): number {
  const { pad } = useKitSize();
  const full = useSceneHeight(kind === "film" ? "film" : "poster");
  return kind === "bare" ? Math.min(full, Math.max(Math.round(full * BARE), pad ? BARE_PAD : 0)) : full;
}

/** Un épisode mène à sa série : son nom au-dessus du titre. */
function SeriesLink({ id, name }: { id: string; name: string }) {
  const router = useRouter();
  return (
    <Press role="link" label={name} hitSlop={12} onPress={() => router.push(`/media/${id}`)} style={st.series}>
      <Txt kind="strong" lines={1}>{name}</Txt>
      <Icon name="caret_right-bold" size={12} />
    </Press>
  );
}

function BlurredPoster({ uri }: { uri: string }) {
  return <Animated.View style={StyleSheet.absoluteFill}><Image source={uri} blurRadius={26} contentFit="cover" accessible={false} style={st.blurred} /></Animated.View>;
}

/** « 2012, 12 min, Science-fiction » ; une série : ses années, ses saisons ; un épisode : sa place. */
function factsOf(view: LibraryFicheView, t: ReturnType<typeof useTranslation<"titleMobile">>["t"]): (string | null)[] {
  const span = view.year === null ? null
    : view.kind !== "Series" || view.endYear === view.year ? String(view.year)
      : view.endYear ? t("yearsUntil", { from: view.year, to: view.endYear })
        : view.status === "Continuing" ? t("yearsSince", { from: view.year }) : String(view.year);
  return [
    view.episodeCode,
    span,
    view.seasonCount ? t("seasons", { count: view.seasonCount }) : view.kind !== "Series" && view.kind !== "BoxSet" && view.runtimeMinutes ? lengthText(view.runtimeMinutes, t) : null,
    view.genres.slice(0, 2).join(", ") || null,
  ];
}

const st = StyleSheet.create({
  // Sous les mots : tout ce que l'image montre encore.
  reach: { position: "absolute", left: 0, right: 0, bottom: 0 },
  front: { alignSelf: "center" },
  aside: { position: "absolute", right: 0, bottom: 4 },
  series: { flexDirection: "row", alignItems: "center", gap: 6, alignSelf: "flex-start", marginBottom: 10 },
  blurred: { position: "absolute", top: -50, left: -50, right: -50, bottom: -50 },
});
