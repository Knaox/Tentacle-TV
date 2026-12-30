import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { cardToggleLabelKey } from "@tentacle-tv/shared";
import { PillButton } from "../../controls/PillButton";
import { RoundButton } from "../../controls/RoundButton";
import { useSkin } from "../../skin/SkinProvider";
import { text } from "../../theme/tokens";
import type { DetailActionsModel, DetailCallbacks } from "./detailTypes";

/**
 * La rangée d'actions de la fiche : UNE pilule au dégradé (Lecture ou
 * Reprendre, avec sa jauge), la pilule « Bande-annonce » quand le titre en a
 * une, puis les ronds dans l'ordre de la pastille des cartes — Ma liste,
 * favori, vu — et « Noter ». Un rond ne dit ce qu'il fait qu'au focus, en
 * dessous de lui ; ce qu'il reste à voir se lit sous la pilule de lecture.
 * Les deux s'écrivent sous la rangée sans la pousser : la page garde leur
 * place (`DetailView`, le pied du premier écran).
 *
 * Contrat : `useCardToggles` (Ma liste, favori, vu et leurs bascules — la
 * logique unique des cartes), `useCardRatingTarget` (la note, et si le titre
 * peut être noté), `useSeriesWatchState` (le libellé d'une série),
 * `useItemTrailer` (la bande-annonce).
 */

type Props = Pick<
  DetailCallbacks,
  "onPlay" | "onTrailer" | "onToggleWatchlist" | "onToggleFavorite" | "onToggleWatched" | "onRate"
> & {
  actions: DetailActionsModel;
  onFocusChange?: (focused: boolean) => void;
};

export const DetailActions = memo(function DetailActions({
  actions,
  onFocusChange,
  onPlay,
  onTrailer,
  onToggleWatchlist,
  onToggleFavorite,
  onToggleWatched,
  onRate,
}: Props) {
  const { t } = useTranslation();
  const skin = useSkin();
  const score = actions.rating?.score ?? null;
  return (
    <View style={styles.row}>
      {actions.play ? (
        <View style={styles.play}>
          <PillButton
            variant="brand"
            icon="play"
            label={actions.play.label}
            progress={actions.play.progress}
            focusKey="detail:primary"
            onPress={onPlay}
            onFocusChange={onFocusChange}
          />
          {actions.play.caption ? (
            <Text style={[styles.caption, { color: skin.ink3 }]} numberOfLines={1}>{actions.play.caption}</Text>
          ) : null}
        </View>
      ) : null}
      {actions.trailer ? (
        <PillButton
          variant="glass"
          icon="trailer"
          label={t("common:trailer")}
          focusKey="detail:trailer"
          onPress={onTrailer}
          onFocusChange={onFocusChange}
        />
      ) : null}
      <RoundButton
        icon="bookmark"
        active={actions.watchlist}
        label={t(`cards:${cardToggleLabelKey("watchlist", actions.watchlist)}`)}
        focusKey="detail:list"
        onPress={onToggleWatchlist}
        onFocusChange={onFocusChange}
      />
      <RoundButton
        icon="heart"
        activeIcon="heartFilled"
        active={actions.favorite}
        label={t(`cards:${cardToggleLabelKey("favorite", actions.favorite)}`)}
        focusKey="detail:favorite"
        onPress={onToggleFavorite}
        onFocusChange={onFocusChange}
      />
      <RoundButton
        icon="watched"
        active={actions.watched}
        label={t(`cards:${cardToggleLabelKey("watched", actions.watched)}`)}
        focusKey="detail:watched"
        onPress={onToggleWatched}
        onFocusChange={onFocusChange}
      />
      {actions.rating ? (
        <RoundButton
          icon="starOutline"
          activeIcon="star"
          active={score !== null}
          label={score !== null ? t("media:detailYourScoreValue", { score }) : t("cards:rateTitle")}
          focusKey="detail:rate"
          onPress={onRate}
          onFocusChange={onFocusChange}
        />
      ) : null}
    </View>
  );
});

const styles = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center", gap: 16 },
  // Son cadre blanc déborde de la pilule : il ne touche pas la voisine.
  play: { marginRight: 12 },
  caption: { ...text.small, position: "absolute", top: "100%", left: 34, marginTop: 12, minWidth: 320 },
});
