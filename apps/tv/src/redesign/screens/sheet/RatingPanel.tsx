import { memo, useCallback, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { rulerAimAfter, rulerReading, scaleAimOf, type RulerAim } from "@tentacle-tv/tv-core";
import { useForcedFocusKey } from "../../focus/focusPreview";
import { Icon } from "../../icons/Icon";
import { RatingStars } from "../../rating/RatingStars";
import { useRemoteHints } from "../../remote/remoteHints";
import { DANGER_INK } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { fonts, text } from "../../theme/tokens";
import { RatingRuler } from "./RatingRuler";
import type { SheetRatingModel } from "./sheetTypes";

/**
 * La note, dans le volet (artefact « Mue TV », `panneau`) : « Votre note » et
 * sa valeur en grand — la valeur visée sur l'échelle, sinon la note posée —,
 * les étoiles (demi-étoiles comprises, dans la couleur vive), une ligne qui
 * dit ce que fera OK (« Noter 7 sur 10 », « Votre note actuelle », « Retirer
 * votre note »), puis l'échelle horizontale (`RatingRuler`) et sa légende.
 *
 * Vue pure : la valeur visée vient du focus de l'échelle (natif, ou figé au
 * banc) ; ce qu'elle dit de la note est la règle de tv-core
 * (`cards/ratingRuler`) ; `onRate(note | null)`.
 */

type Translate = (key: string, options?: Record<string, unknown>) => string;

/** La ligne, mise en mots, de chaque sens que tv-core lui donne. */
const LINES: Record<ReturnType<typeof rulerReading>["line"], (t: Translate, aim: RulerAim | null, current: number | null) => string> = {
  pending: () => "",
  remove: (t, _aim, current) => t("reco:removeRatingAria", { score: current }),
  rate: (t, aim) => t("reco:rateAria", { score: aim }),
  current: (t) => t("cards:currentRating"),
  unrated: (t) => t("cards:notRatedYet"),
};

export const RatingPanel = memo(function RatingPanel({
  rating,
  width,
  onRate,
}: {
  rating: SheetRatingModel;
  /** La largeur de l'échelle. */
  width: number;
  onRate?: (score: number | null) => void;
}) {
  const { t } = useTranslation();
  const hints = useRemoteHints();
  const skin = useSkin();
  const [nativeAim, setNativeAim] = useState<RulerAim | null>(null);
  const forced = useForcedFocusKey();
  const aim = forced !== null ? scaleAimOf(forced) : nativeAim;
  const onAim = useCallback((next: RulerAim, focused: boolean) => {
    setNativeAim((now) => rulerAimAfter(now, next, focused));
  }, []);

  const { current, pending = false } = rating;
  const reading = rulerReading(aim, current, pending);
  // Sans note, la ligne sous les étoiles le dit : pas de tiret géant.
  const big = reading.value === "pending" ? "…" : reading.value === "none" ? "" : t("reco:ratingValue", { score: reading.value });
  const line = LINES[reading.line](t, aim, current);

  return (
    <View>
      <View style={styles.block}>
        <View style={styles.head}>
          <Text style={[styles.label, { color: skin.ink }]}>{t("reco:yourRating")}</Text>
          <Text style={[text.d2, styles.big, { color: skin.ink }]}>{big}</Text>
        </View>
        <RatingStars score={reading.stars} size={64} gap={14} fill={skin.key} outline={skin.fill2} dim={reading.dim} />
        <Text style={[styles.line, { color: reading.line === "remove" ? DANGER_INK : skin.ink2 }]} numberOfLines={1}>{line}</Text>
      </View>
      <RatingRuler current={current} pending={pending} aim={aim} width={width} onAim={onAim} onRate={onRate} />
      <View style={styles.hint}>
        <Icon name="chevronLeft" size={22} color={skin.ink3} />
        <Icon name="chevronRight" size={22} color={skin.ink3} />
        <Text style={[styles.hintText, { color: skin.ink3 }]}>{t(hints.ratingRuler)}</Text>
      </View>
    </View>
  );
});

const styles = StyleSheet.create({
  block: { paddingHorizontal: 20, gap: 14, alignItems: "flex-start" },
  head: { alignSelf: "stretch", minHeight: 62, flexDirection: "row", alignItems: "center", justifyContent: "space-between" },
  label: { ...fonts.bold, fontSize: 28, lineHeight: 40 },
  big: { fontVariant: ["tabular-nums"] },
  line: { ...fonts.semibold, fontSize: 27, lineHeight: 36, minHeight: 36, marginBottom: 14 },
  hint: { flexDirection: "row", alignItems: "center", justifyContent: "center", gap: 2, marginTop: 10 },
  hintText: { ...fonts.medium, fontSize: 23, lineHeight: 30, marginLeft: 8 },
});
