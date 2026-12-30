import { memo, useCallback, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { rulerAimAfter, rulerLabelAfter, rulerScore, scaleAimOf, type RulerAim, type RulerLabel } from "@tentacle-tv/tv-core";
import { useForcedFocusKey } from "../../focus/focusPreview";
import { RatingStars } from "../../rating/RatingStars";
import { useSkin } from "../../skin/SkinProvider";
import { fonts, text } from "../../theme/tokens";
import { RatingRuler } from "./RatingRuler";
import type { SheetRatingModel } from "./sheetTypes";

/**
 * La note, dans le volet (artefact « Mue TV », `panneau`) : « Votre note » et
 * sa valeur en grand, les cinq étoiles, puis l'échelle. Ce qui s'écrit est
 * toujours le cran du centre : la visée, sinon la note posée, sinon 5. Son nom,
 * lui, dit le dernier OK (« Votre note, enregistrée », « Pas encore noté »).
 *
 * Vue pure : la visée vient du focus de l'échelle (natif, ou figé au banc) ; ce
 * qu'elle dit de la note est la règle de tv-core (`cards/ratingRuler`).
 */

const LABEL_KEYS: Record<RulerLabel, string> = {
  yours: "reco:yourRating",
  saved: "cards:sheet.ratingSaved",
  unrated: "cards:notRatedYet",
};

export const RatingPanel = memo(function RatingPanel({ rating, width, onRate, onReached }: {
  rating: SheetRatingModel;
  /** La largeur de l'échelle. */
  width: number;
  onRate?: (score: number | null) => void;
  /** Le focus arrive sur l'échelle. */
  onReached?: () => void;
}) {
  const { t } = useTranslation();
  const { ink } = useSkin();
  const [nativeAim, setNativeAim] = useState<RulerAim | null>(null);
  const forced = useForcedFocusKey();
  const aim = forced !== null ? scaleAimOf(forced) : nativeAim;
  const onAim = useCallback((next: RulerAim, focused: boolean) => {
    setNativeAim((now) => rulerAimAfter(now, next, focused));
    if (focused) onReached?.();
  }, [onReached]);

  const [label, setLabel] = useState<RulerLabel>("yours");
  const rate = useCallback((next: number | null) => {
    setLabel(rulerLabelAfter(next));
    onRate?.(next);
  }, [onRate]);

  const { current, pending = false } = rating;
  const score = rulerScore(aim, current, pending);
  return (
    <>
      <View style={styles.block}>
        <View style={styles.head}>
          <Text style={[styles.label, { color: ink }]}>{t(LABEL_KEYS[label])}</Text>
          <Text style={[text.d2, styles.value, { color: ink }]}>{score === null ? "…" : t("reco:ratingValue", { score })}</Text>
        </View>
        <View style={styles.stars}>
          <RatingStars score={score} />
        </View>
      </View>
      <RatingRuler current={current} pending={pending} aim={aim} width={width} onAim={onAim} onRate={rate} />
    </>
  );
});

const styles = StyleSheet.create({
  block: { paddingHorizontal: 20 },
  // 62 × 0,98 : la boîte du chiffre, que React Native arrondit.
  head: { height: 60.8, flexDirection: "row", alignItems: "center", justifyContent: "space-between" },
  label: { ...fonts.text[700], fontSize: 28, lineHeight: 40 },
  // Calé à droite, le chiffre s'arrête deux points trop tôt : l'espace serré des lettres vaut aussi après la dernière.
  value: { fontVariant: ["tabular-nums"], left: 2 },
  stars: { marginTop: 10, marginBottom: 16 },
});
