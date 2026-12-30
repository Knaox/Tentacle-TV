import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { cardToggleLabelKey } from "@tentacle-tv/shared";
import { PillButton } from "../../controls/PillButton";
import { RoundButton } from "../../controls/RoundButton";
import { usePageFocus } from "./DetailStage";
import type { DetailActionsModel, DetailCallbacks } from "./detailTypes";

/**
 * Les boutons de la fiche : la LECTURE au dégradé (« Reprendre à 3:18 »), sans
 * jauge ni ce qu'il en reste ; la bande-annonce quand le titre en a une ; puis
 * quatre ronds, Ma liste, favori, vu, noter — leur dessin plein, à la couleur
 * vive, quand l'état est posé.
 *
 * Contrat : `useCardToggles` (la logique unique des cartes),
 * `useCardRatingTarget` (la note, et si le titre peut être noté),
 * `useSeriesWatchState` (l'épisode d'une série), `useItemTrailer`.
 */

type Props = Pick<
  DetailCallbacks,
  "onPlay" | "onTrailer" | "onToggleWatchlist" | "onToggleFavorite" | "onToggleWatched" | "onRate"
> & {
  actions: DetailActionsModel;
};

export const DetailActions = memo(function DetailActions({
  actions,
  onPlay,
  onTrailer,
  onToggleWatchlist,
  onToggleFavorite,
  onToggleWatched,
  onRate,
}: Props) {
  const { t } = useTranslation();
  const score = actions.rating?.score ?? null;
  const onFocusChange = usePageFocus();
  return (
    <View style={styles.row}>
      {actions.play ? <PillButton variant="brand" icon="play" label={actions.play} focusKey="detail:primary" onFocusChange={onFocusChange} onPress={onPlay} /> : null}
      {actions.trailer ? <PillButton icon="trailer" label={t("common:trailer")} focusKey="detail:trailer" onFocusChange={onFocusChange} onPress={onTrailer} /> : null}
      <RoundButton
        icon="bookmark"
        active={actions.watchlist}
        label={t(`cards:${cardToggleLabelKey("watchlist", actions.watchlist)}`)}
        focusKey="detail:list"
        onFocusChange={onFocusChange}
        onPress={onToggleWatchlist}
      />
      <RoundButton
        icon="heart"
        active={actions.favorite}
        label={t(`cards:${cardToggleLabelKey("favorite", actions.favorite)}`)}
        focusKey="detail:favorite"
        onFocusChange={onFocusChange}
        onPress={onToggleFavorite}
      />
      <RoundButton
        icon="watched"
        active={actions.watched}
        label={t(`cards:${cardToggleLabelKey("watched", actions.watched)}`)}
        focusKey="detail:watched"
        onFocusChange={onFocusChange}
        onPress={onToggleWatched}
      />
      {actions.rating ? (
        <RoundButton
          icon="starOutline"
          activeIcon="star"
          active={score !== null}
          label={score !== null ? t("media:detailYourScoreValue", { score }) : t("cards:rateTitle")}
          focusKey="detail:rate"
          onFocusChange={onFocusChange}
          onPress={onRate}
        />
      ) : null}
    </View>
  );
});

const styles = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center", gap: 16 },
});
