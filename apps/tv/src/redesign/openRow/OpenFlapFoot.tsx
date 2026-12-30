import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { MY_TITLE_PERCENT_KEY } from "@tentacle-tv/shared";
import { tvRating } from "@tentacle-tv/tv-core";
import type { AbsentModel, CardModel } from "../cards/cardTypes";
import { Icon, type IconName } from "../icons/Icon";
import type { ArrivalModel } from "../requests/arrivalTypes";
import { useArrivalPercent } from "../requests/useArrivalPercent";
import { useSkin } from "../skin/SkinProvider";
import { fonts } from "../theme/tokens";
import { isActionHint } from "./flapText";

/**
 * Le PIED du rabat (artefact « Mue TV », `.ft`) : la note, puis les états posés
 * — Ma liste, favori, vu —, et ce qu'il reste d'un titre commencé. Rien d'autre.
 * Un titre absent dit l'état de sa demande, ou comment le demander.
 */
export const OpenFlapFoot = memo(function OpenFlapFoot({ card, size }: { card: CardModel; size: number }) {
  const { i18n } = useTranslation();
  const { ink, ink2, key } = useSkin();
  const { markers } = card;
  const words = { fontSize: size, lineHeight: Math.round(size * 1.42) };
  /** Les pictogrammes de l'artefact : un corps et cinquième. */
  const glyph = Math.round(size * 1.2);
  if (card.absent) {
    const hint = isActionHint(card.focusNote) ? card.focusNote : undefined;
    return (
      <View style={styles.foot}>
        <AbsentWords absent={card.absent} hint={hint} style={[styles.said, words, { color: key }]} />
      </View>
    );
  }
  return (
    <View style={styles.foot}>
      {markers.communityRating !== null ? (
        <View style={styles.score}>
          <Icon name="star" size={glyph} color={ink} />
          <Text style={[styles.value, words, { color: ink }]}>{tvRating(markers.communityRating, i18n.language)}</Text>
        </View>
      ) : null}
      {STATES.map(([kind, icon]) => (markers.statuses.includes(kind) ? <Icon key={kind} name={icon} filled size={glyph} color={ink2} /> : null))}
      {card.progress !== undefined && card.remaining ? <Text style={[styles.said, words, { color: key }]} numberOfLines={1}>{card.remaining}</Text> : null}
    </View>
  );
});

/** Les états, dans l'ordre de l'artefact (`STATE`, `js/kit.js`). */
const STATES: ReadonlyArray<readonly ["watchlist" | "favorite" | "watched", IconName]> = [["watchlist", "bookmark"], ["favorite", "heart"], ["watched", "watched"]];

type WordsStyle = React.ComponentProps<typeof Text>["style"];

/** « Pas dans la bibliothèque », « OK : demander », « En cours · 40 % ». */
function AbsentWords({ absent, hint, style }: { absent: AbsentModel; hint?: string; style: WordsStyle }) {
  if (absent.arrival) return <ArrivalWords arrival={absent.arrival} label={absent.label} style={style} />;
  return <Text style={style} numberOfLines={1}>{absent.tone === "neutral" ? hint ?? absent.label : absent.label}</Text>;
}

/** « En cours, 72 % ». */
function ArrivalWords({ arrival, label, style }: { arrival: ArrivalModel; label: string; style: WordsStyle }) {
  const { t } = useTranslation();
  const percent = useArrivalPercent(arrival);
  const value = arrival.state === "arriving" && percent !== null ? t(MY_TITLE_PERCENT_KEY, { percent: Math.floor(percent) }) : null;
  return <Text style={style} numberOfLines={1}>{[label, value].filter(Boolean).join(", ")}</Text>;
}

/** La hauteur du pied : une ligne, qu'il y ait quelque chose à dire ou non — le résumé ne bouge pas. */
const FOOT = 34;

const styles = StyleSheet.create({
  foot: { flexDirection: "row", alignItems: "center", gap: 20, height: FOOT },
  score: { flexDirection: "row", alignItems: "center", gap: 8 },
  value: { ...fonts.text[650], fontVariant: ["tabular-nums"] },
  said: { ...fonts.text[650], flexShrink: 1 },
});
