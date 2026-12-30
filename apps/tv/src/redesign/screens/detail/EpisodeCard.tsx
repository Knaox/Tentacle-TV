import { memo } from "react";
import { Image, StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { CardMarkers } from "@tentacle-tv/shared";
import { CardFrame } from "../../cards/CardFrame";
import { CardFocusFooter } from "../../cards/CardFocusFooter";
import { CardMarkerLayer } from "../../cards/CardMarkerLayer";
import { CardQualityBadges } from "../../cards/CardQualityBadges";
import { CardShell } from "../../cards/CardShell";
import { useCardFocused } from "../../cards/useCardFocused";
import { useSkin } from "../../skin/SkinProvider";
import { colors, fonts } from "../../theme/tokens";
import type { EpisodeBadge, EpisodeModel } from "./detailTypes";

/**
 * La grande vignette d'un épisode (528 × 297) : son image, la marque « vu »
 * en haut à droite et la jauge au pied (les marqueurs des cartes), le badge
 * Reprendre / À suivre / Épisode actuel en haut à gauche ; dessous, « 3. Le
 * titre », la durée, puis le résumé. Au focus : le cadre blanc
 * (`CardFrame`) et, quand
 * l'appui long ouvre la feuille, « Maintenir OK : plus d'options » sous elle
 * (`CardFocusFooter`, comme toute carte qui s'ouvre par l'appui maintenu) ;
 * dans l'image, en bas à droite, la qualité de l'épisode
 * (`CardQualityBadges`). L'image suit le pouce, la légende reste droite
 * (`CardShell`).
 */

export const EPISODE_CARD = { width: 528, height: 297, radius: 16 } as const;

const WATCHED: CardMarkers = { communityRating: null, userScore: null, statuses: ["watched"], device: null };
const NONE: CardMarkers = { communityRating: null, userScore: null, statuses: [], device: null };

const BADGE_KEY: Record<EpisodeBadge, string> = {
  resume: "common:resume",
  upNext: "common:nextEpisode",
  current: "common:currentEpisode",
};

function Caption({ episode, holdHint }: { episode: EpisodeModel; holdHint: boolean }) {
  const { ink, ink2, ink3 } = useSkin();
  const title = episode.number !== undefined ? `${episode.number}. ${episode.title}` : episode.title;
  return (
    <View style={styles.caption}>
      <Text style={[styles.title, { color: ink }]} numberOfLines={1}>{title}</Text>
      {episode.meta ? <Text style={[styles.meta, { color: ink3 }]} numberOfLines={1}>{episode.meta}</Text> : null}
      {episode.overview ? <Text style={[styles.overview, { color: ink2 }]} numberOfLines={2}>{episode.overview}</Text> : null}
      <CardFocusFooter hold={holdHint} width={EPISODE_CARD.width} />
    </View>
  );
}

/** Sans image : le numéro de l'épisode, en grand, sur la couleur de la page. */
function MissingStill({ number }: { number?: number }) {
  const { bg2, fill2 } = useSkin();
  return (
    <View style={[styles.missing, { backgroundColor: bg2 }]}>
      <Text style={[styles.missingNumber, { color: fill2 }]}>{number ?? ""}</Text>
    </View>
  );
}

/** Celui qu'on reprend ou qui suit, à la couleur vive du titre ; celui de la fiche ouverte, en sombre. */
function Badge({ badge }: { badge: EpisodeBadge }) {
  const { t } = useTranslation();
  const { key, onKey } = useSkin();
  const current = badge === "current";
  return (
    <View style={[styles.badge, { backgroundColor: current ? CURRENT_BADGE : key }]}>
      <Text style={[styles.badgeText, { color: current ? colors.onMedia : onKey }]}>{t(BADGE_KEY[badge])}</Text>
    </View>
  );
}

/** Le sombre de la marque « vu » : lisible sur toute image. */
const CURRENT_BADGE = "#17131e";

export const EpisodeCard = memo(function EpisodeCard({
  episode,
  focusKey,
  onPress,
  onLongPress,
  onFocusChange,
}: {
  episode: EpisodeModel;
  focusKey: string;
  onPress?: () => void;
  onLongPress?: () => void;
  onFocusChange?: (focused: boolean) => void;
}) {
  const badge = episode.badge ?? null;
  const { focused, onTargetFocusChange } = useCardFocused(focusKey, onFocusChange);
  const markers = episode.watched ? WATCHED : NONE;
  const progress = episode.watched ? undefined : episode.progress;
  return (
    <CardShell
      focusKey={focusKey}
      width={EPISODE_CARD.width}
      frameHeight={EPISODE_CARD.height}
      onPress={onPress}
      onLongPress={onLongPress}
      onTargetFocusChange={onTargetFocusChange}
      accessibilityLabel={episode.title}
      frame={
        <CardFrame
          width={EPISODE_CARD.width}
          height={EPISODE_CARD.height}
          radius={EPISODE_CARD.radius}
          focused={focused}
          focusLayer={
            episode.quality ? (
              <CardQualityBadges quality={episode.quality} focused={focused} width={EPISODE_CARD.width} markers={markers} progress={progress} compact={false} logo={false} />
            ) : undefined
          }
        >
          {episode.imageUri ? (
            <Image source={{ uri: episode.imageUri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} />
          ) : (
            <MissingStill number={episode.number} />
          )}
          <CardMarkerLayer markers={markers} progress={progress} />
          {badge ? <Badge badge={badge} /> : null}
        </CardFrame>
      }
    >
      <Caption episode={episode} holdHint={focused && onLongPress !== undefined} />
    </CardShell>
  );
});

const styles = StyleSheet.create({
  missing: { flex: 1, justifyContent: "flex-end", paddingHorizontal: 26, paddingBottom: 6 },
  missingNumber: { ...fonts.display, fontSize: 180, lineHeight: 190 },
  badge: { position: "absolute", top: 14, left: 14, height: 38, paddingHorizontal: 15, borderRadius: 19, justifyContent: "center" },
  badgeText: { ...fonts.text[650], fontSize: 22 },
  caption: { marginTop: 20 },
  title: { ...fonts.text[650], fontSize: 27, lineHeight: 36 },
  meta: { ...fonts.text[500], fontSize: 24, lineHeight: 32 },
  overview: { ...fonts.text[500], fontSize: 24, lineHeight: 33, marginTop: 8 },
});
