import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Svg, { Path } from "react-native-svg";
import { useTranslation } from "react-i18next";
import { MY_TITLE_PERCENT_KEY, STAR_PATH, STAR_VIEWBOX, formatCommunityRating, formatUserScore } from "@tentacle-tv/shared";
import { FOCUS_HOLD_MS } from "@tentacle-tv/tv-core";
import type { AbsentModel, CardModel, CardQuality } from "../cards/cardTypes";
import { useQualityBadges } from "../cards/qualityBadgeSource";
import { ToggleGlyph } from "../cards/ToggleGlyph";
import { useDwell } from "../motion/Reveal";
import type { ArrivalModel } from "../requests/arrivalTypes";
import { useArrivalPercent } from "../requests/useArrivalPercent";
import { useSkin } from "../skin/SkinProvider";
import { fonts } from "../theme/tokens";
import { isActionHint } from "./flapText";

/**
 * Le PIED du rabat : la note, la sienne, Ma liste, favori et « vu », ce qu'il
 * reste à voir (ou ce que fait OK, quand ce n'est pas ouvrir la fiche), et la
 * qualité à droite — le 4K d'abord, ce qui tient. Un titre absent dit l'état
 * de sa demande, ou comment le demander.
 */
export const OpenFlapFoot = memo(function OpenFlapFoot({ card, focused, size, okHint }: {
  card: CardModel;
  focused: boolean;
  size: number;
  okHint?: string;
}) {
  const { ink, ink2, key } = useSkin();
  const { markers } = card;
  const words = { fontSize: size, lineHeight: Math.round(size * 1.3) };
  if (card.absent) {
    const hint = isActionHint(card.focusNote) ? card.focusNote : undefined;
    return (
      <View style={styles.foot}>
        <AbsentWords absent={card.absent} hint={hint} style={[styles.said, words, { color: key }]} />
      </View>
    );
  }
  const said = (card.progress !== undefined ? card.remaining : undefined) ?? okHint;
  return (
    <View style={styles.foot}>
      {markers.communityRating !== null ? <Score value={formatCommunityRating(markers.communityRating)} color={ink} size={size} /> : null}
      {markers.userScore !== null ? <Score value={formatUserScore(markers.userScore)} color={key} size={size} /> : null}
      {markers.statuses.map((kind) => (
        <ToggleGlyph key={kind} kind={kind} active color={ink2} size={size + 4} />
      ))}
      {said ? <Text style={[styles.said, words, { color: key }]} numberOfLines={1}>{said}</Text> : null}
      {card.quality ? <QualityTags quality={card.quality} focused={focused} /> : null}
    </View>
  );
});

function Score({ value, color, size }: { value: string; color: string; size: number }) {
  return (
    <View style={styles.score}>
      <Svg width={size} height={size} viewBox={STAR_VIEWBOX}>
        <Path d={STAR_PATH} fill={color} />
      </Svg>
      <Text style={[styles.value, { color, fontSize: size }]}>{value}</Text>
    </View>
  );
}

/** Les pastilles de qualité : celles qui ne tiennent pas ENTIÈRES passent à la ligne, hors de vue. */
function QualityTags({ quality, focused }: { quality: CardQuality; focused: boolean }) {
  const { ink, fill2 } = useSkin();
  const held = useDwell(focused, FOCUS_HOLD_MS);
  const badges = useQualityBadges(quality, held);
  if (!badges?.length) return null;
  return (
    <View style={styles.tags}>
      {badges.map((badge) => (
        <Text key={badge.kind} style={[styles.tag, { color: ink, backgroundColor: fill2 }]} numberOfLines={1}>{badge.short}</Text>
      ))}
    </View>
  );
}

type WordsStyle = React.ComponentProps<typeof Text>["style"];

/** « Pas dans la bibliothèque », « OK : demander », « En cours · 40 % ». */
function AbsentWords({ absent, hint, style }: { absent: AbsentModel; hint?: string; style: WordsStyle }) {
  if (absent.arrival) return <ArrivalWords arrival={absent.arrival} label={absent.label} style={style} />;
  return <Text style={style} numberOfLines={1}>{absent.tone === "neutral" ? hint ?? absent.label : absent.label}</Text>;
}

function ArrivalWords({ arrival, label, style }: { arrival: ArrivalModel; label: string; style: WordsStyle }) {
  const { t } = useTranslation();
  const percent = useArrivalPercent(arrival);
  const value = arrival.state === "arriving" && percent !== null ? t(MY_TITLE_PERCENT_KEY, { percent: Math.floor(percent) }) : null;
  return <Text style={style} numberOfLines={1}>{[label, value].filter(Boolean).join(" · ")}</Text>;
}

/** La hauteur du pied : une ligne, qu'il y ait quelque chose à dire ou non — le résumé ne bouge pas. */
const FOOT = 36;

const styles = StyleSheet.create({
  foot: { flexDirection: "row", alignItems: "center", gap: 18, height: FOOT },
  score: { flexDirection: "row", alignItems: "center", gap: 8 },
  value: { ...fonts.text[650], fontVariant: ["tabular-nums"] },
  said: { ...fonts.text[650], flexShrink: 1 },
  tags: { flex: 1, flexDirection: "row", flexWrap: "wrap", justifyContent: "flex-end", columnGap: 8, rowGap: FOOT, height: FOOT, overflow: "hidden" },
  tag: { ...fonts.text[650], fontSize: 20, lineHeight: 28, paddingHorizontal: 10, paddingVertical: 2, marginVertical: 2, borderRadius: 8, overflow: "hidden" },
});
