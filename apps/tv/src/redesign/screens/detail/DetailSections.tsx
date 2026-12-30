import { memo, useMemo } from "react";
import { StyleSheet, Text } from "react-native";
import { useTranslation } from "react-i18next";
import type { CardModel } from "../../cards/cardTypes";
import { FocusSection } from "../../focus/FocusSection";
import { MediaRow } from "../../rows/MediaRow";
import { useSkin } from "../../skin/SkinProvider";
import { text } from "../../theme/tokens";
import { Billing, splitBilling } from "./Billing";
import { CastRow } from "./CastRow";
import { DETAIL_LEFT, DetailSection, SECTION_RANK } from "./DetailSection";
import { EpisodeRail } from "./EpisodeRail";
import { ExtrasRow } from "./ExtrasRow";
import { SagaRow } from "./SagaRow";
import { SeasonTabs } from "./SeasonTabs";
import type {
  CrewGroupModel,
  DetailCallbacks,
  DetailSectionKey,
  EpisodesModel,
  ExtraModel,
  PersonModel,
  SagaModel,
} from "./detailTypes";

/**
 * Ce que la fiche montre en descendant, dans l'ordre : le contenu d'une
 * collection, les saisons et leurs épisodes, le générique, les extras, la saga, les titres similaires. Une section vide ne s'affiche pas.
 * Chaque ligne focalisable est une SECTION (`FocusSection`, clé `detail:*`) :
 * HAUT / BAS passe à la voisine, au plus proche ; la page s'ancre sur la
 * section qui la porte (`DetailSection`).
 */

/** Plus d'une saison à montrer, présente ou manquante : la bande des saisons
 *  tient lieu de titre à la section. Une seule : son nom suffit. */
function hasTabs(episodes: EpisodesModel): boolean {
  return episodes.seasons.length + (episodes.missing?.length ?? 0) > 1;
}

export interface DetailSectionsProps extends DetailCallbacks {
  episodes?: EpisodesModel | null;
  collection?: CardModel[];
  cast?: PersonModel[];
  crew?: CrewGroupModel[];
  extras?: ExtraModel[];
  saga?: SagaModel | null;
  similar?: CardModel[];
  onSectionLayout: (key: DetailSectionKey, y: number, height: number) => void;
}

export const DetailSections = memo(function DetailSections({
  episodes,
  collection,
  cast,
  crew,
  extras,
  saga,
  similar,
  onSectionLayout,
  onSelectSeason,
  onFocusSeason,
  onRequestSeason,
  onPlayEpisode,
  onLongPressEpisode,
  onOpenPerson,
  onOpenExtra,
  onOpenSagaEntry,
  onLongPressSagaEntry,
  onOpenCard,
  onLongPressCard,
}: DetailSectionsProps) {
  const { t } = useTranslation();
  const { ink3 } = useSkin();
  const billing = useMemo(() => splitBilling(crew ?? []), [crew]);
  return (
    <>
      {collection?.length ? (
        <DetailSection sectionKey="collection" onLayout={onSectionLayout}>
          <FocusSection focusKey="detail:collection">
            <MediaRow
              rowKey="collection"
              title={t("common:collectionContent")}
              cards={collection}
              variant="poster"
              inset={DETAIL_LEFT}
              stageRank={SECTION_RANK.collection}
              onPressCard={onOpenCard ? (card) => onOpenCard("collection", card) : undefined}
              onLongPressCard={onLongPressCard}
            />
          </FocusSection>
        </DetailSection>
      ) : null}
      {episodes ? (
        <DetailSection sectionKey="episodes" title={hasTabs(episodes) ? undefined : (episodes.seasons[0]?.label ?? t("common:seasonsEpisodes"))} onLayout={onSectionLayout}>
          {hasTabs(episodes) ? (
            <SeasonTabs
              seasons={episodes.seasons}
              missing={episodes.missing}
              selectedId={episodes.selectedSeasonId}
              onSelect={onSelectSeason}
              onFocusSeason={onFocusSeason}
              onRequestSeason={onRequestSeason}
            />
          ) : null}
          <EpisodeRail
            key={episodes.selectedSeasonId}
            episodes={episodes.episodes}
            anchorIndex={episodes.anchorIndex}
            onPlay={onPlayEpisode}
            onLongPress={onLongPressEpisode}
          />
        </DetailSection>
      ) : null}
      {cast?.length || crew?.length ? (
        <DetailSection sectionKey="cast" title={t("media:credits")} onLayout={onSectionLayout}>
          {/* Du texte pur, en grand, comme sur une affiche ; seuls les portraits prennent le focus. */}
          <Billing groups={billing.lead} />
          {cast?.length ? <CastRow people={cast} stageRank={SECTION_RANK.cast} onOpen={onOpenPerson} /> : null}
          <Billing groups={billing.rest} />
        </DetailSection>
      ) : null}
      {extras?.length ? (
        <DetailSection sectionKey="extras" title={t("common:extras")} onLayout={onSectionLayout}>
          <ExtrasRow extras={extras} stageRank={SECTION_RANK.extras} onOpen={onOpenExtra} />
        </DetailSection>
      ) : null}
      {saga && saga.entries.length > 1 ? (
        <DetailSection
          sectionKey="saga"
          title={saga.title}
          accessory={<Text style={[styles.summary, { color: ink3 }]} numberOfLines={1}>{saga.summary}</Text>}
          onLayout={onSectionLayout}
        >
          <SagaRow
            entries={saga.entries}
            stageRank={SECTION_RANK.saga}
            onOpen={onOpenSagaEntry}
            onLongPress={onLongPressSagaEntry}
          />
        </DetailSection>
      ) : null}
      {similar?.length ? (
        <DetailSection sectionKey="similar" onLayout={onSectionLayout}>
          <FocusSection focusKey="detail:similar">
            <MediaRow
              rowKey="similar"
              title={t("common:similarTitles")}
              cards={similar}
              variant="poster"
              inset={DETAIL_LEFT}
              stageRank={SECTION_RANK.similar}
              onPressCard={onOpenCard ? (card) => onOpenCard("similar", card) : undefined}
              onLongPressCard={onLongPressCard}
            />
          </FocusSection>
        </DetailSection>
      ) : null}
    </>
  );
});

const styles = StyleSheet.create({
  summary: { ...text.small, flexShrink: 1 },
});
