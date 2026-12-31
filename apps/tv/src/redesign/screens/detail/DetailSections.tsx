import { memo, useMemo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { DETAIL_ANCHOR_TOP, detailPlan, type DetailBlock, type DetailSection as SectionKey } from "@tentacle-tv/tv-core";
import { TV_STAGE } from "@tentacle-tv/theme";
import type { CardModel } from "../../cards/cardTypes";
import { useCardFrame } from "../../cards/cardSizeMode";
import { useOpenCardMetrics } from "../../openRow/OpenCardPage";
import { RowHeader } from "../../rows/RowHeader";
import { creditLines } from "./creditLines";
import { Credits } from "./Credits";
import { DetailCardRow } from "./DetailCardRow";
import { belowCredits, creditLinesAbove, creditsHeight, DETAIL_LEFT, EXTRAS_CHROME } from "./detailLayout";
import { DetailSection } from "./DetailSection";
import type { CreditsModel, DetailCallbacks, EpisodesModel, ExtraModel, SagaModel } from "./detailTypes";
import { EpisodeRail } from "./EpisodeRail";
import { EXTRA_CARD, ExtrasRow } from "./ExtrasRow";
import { SeasonTabs } from "./SeasonTabs";

/**
 * Ce que la fiche montre en descendant, dans l'ordre de l'artefact : les
 * saisons et leurs épisodes, le générique, les bandes-annonces et les extras,
 * la collection du film, « Dans les mêmes eaux ». Un bloc vide n'existe pas.
 *
 * L'ordre et la place du générique sont une règle (tv-core `detailPlan`) : du
 * texte, sans focus, écrit au-dessus du premier bloc qui le suit et dans le
 * même bloc — la page s'ancre sur lui quand le focus y descend. Il prend les
 * lignes que ce bloc lui laisse à l'écran (`creditLinesAbove`).
 */

export interface DetailSectionsProps extends DetailCallbacks {
  episodes?: EpisodesModel | null;
  credits?: CreditsModel | null;
  extras?: ExtraModel[];
  saga?: SagaModel | null;
  similar?: CardModel[];
  onSectionLayout: (section: SectionKey, y: number, height: number) => void;
}

/** Ce que la fiche a à montrer sous l'en-tête. */
export function planOf({ episodes, credits, extras, saga, similar }: Pick<DetailSectionsProps, "episodes" | "credits" | "extras" | "saga" | "similar">) {
  return detailPlan({
    episodes: !!episodes,
    credits: !!credits,
    extras: !!extras?.length,
    saga: (saga?.cards.length ?? 0) > 1,
    similar: !!similar?.length,
  });
}

/** Une fiche dont le générique ferme la page a la place de l'écrire entier. */
const LAST_LINES = 5;

export const DetailSections = memo(function DetailSections(props: DetailSectionsProps) {
  const { episodes, credits, extras, saga, similar, onSectionLayout } = props;
  const { t } = useTranslation();
  const { height } = useOpenCardMetrics();
  const { height: extraHeight } = useCardFrame(EXTRA_CARD);
  const plan = useMemo(() => planOf({ episodes, credits, extras, saga, similar }), [episodes, credits, extras, saga, similar]);
  const lead = plan.blocks.find((block) => block.credits);
  const lines = useMemo(() => {
    if (!credits) return [];
    const max = plan.creditsLast ? LAST_LINES : creditLinesAbove(lead?.section === "extras" ? EXTRAS_CHROME + extraHeight : creditsHeight(0) + height);
    return creditLines(credits, max);
  }, [credits, plan.creditsLast, lead?.section, height, extraHeight]);

  const content = ({ section, credits: under }: DetailBlock, rank: number): ReactNode => {
    const top = under ? belowCredits(lines.length) : DETAIL_ANCHOR_TOP;
    switch (section) {
      case "episodes":
        return episodes ? <Episodes {...props} episodes={episodes} /> : null;
      case "extras":
        return <ExtrasRow extras={extras ?? []} stageRank={rank} onOpen={props.onOpenExtra} />;
      case "saga":
        return saga ? (
          <DetailCardRow
            rowKey="saga"
            section="detail:saga"
            title={saga.title}
            note={saga.summary}
            cards={saga.cards}
            top={top}
            rank={rank}
            onPressCard={props.onOpenSagaCard}
            onLongPressCard={props.onLongPressSagaCard}
          />
        ) : null;
      case "similar":
        return (
          <DetailCardRow
            rowKey="similar"
            section="detail:similar"
            title={t("tvDetail:sameWaters")}
            cards={similar ?? []}
            top={top}
            rank={rank}
            onPressCard={props.onOpenCard}
            onLongPressCard={props.onLongPressCard}
          />
        );
    }
  };

  return (
    <>
      {plan.blocks.map((block, rank) => {
        const previous = plan.blocks[rank - 1]?.section;
        const tight = previous === "saga" || previous === "similar";
        const heading = block.section === "extras" ? <RowHeader title={t("tvDetail:extras")} inset={DETAIL_LEFT} /> : null;
        return (
          <DetailSection
            key={block.section}
            section={block.section}
            rank={rank}
            tight={tight}
            lead={block.credits ? <View style={styles.credits}><Credits lines={lines} /></View> : null}
            onLayout={onSectionLayout}
          >
            {heading}
            {content(block, rank)}
          </DetailSection>
        );
      })}
      {plan.creditsLast ? <View style={styles.last}><Credits lines={lines} /></View> : null}
    </>
  );
});

/** Les pastilles des saisons (ou, sur la fiche d'un épisode, le nom de la sienne), puis ses épisodes. */
function Episodes({ episodes, onSelectSeason, onFocusSeason, onRequestSeason, onPlayEpisode, onLongPressEpisode }: DetailCallbacks & { episodes: EpisodesModel }) {
  return (
    <>
      {episodes.title !== undefined ? (
        <RowHeader title={episodes.title} inset={DETAIL_LEFT} />
      ) : (
        <SeasonTabs
          seasons={episodes.seasons}
          missing={episodes.missing}
          selectedId={episodes.selectedSeasonId}
          onSelect={onSelectSeason}
          onFocusSeason={onFocusSeason}
          onRequestSeason={onRequestSeason}
        />
      )}
      <EpisodeRail
        key={episodes.selectedSeasonId}
        episodes={episodes.episodes}
        anchorIndex={episodes.anchorIndex}
        onPlay={onPlayEpisode}
        onLongPress={onLongPressEpisode}
      />
    </>
  );
}

const styles = StyleSheet.create({
  credits: { marginBottom: TV_STAGE.row.spacing },
  last: { marginTop: TV_STAGE.row.spacing },
});
