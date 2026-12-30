import { useCallback, useMemo, useState } from "react";
import type { NativeStackScreenProps } from "@react-navigation/native-stack";
import { useMediaItem } from "@tentacle-tv/api-client";
import { DETAIL_RAIL_KEY, detailEntryKey, rateTargetVariant } from "@tentacle-tv/tv-core";
import type { RootStackParamList } from "../../navigation/types";
import type { CardSheetTarget } from "../../components/cards/actions/cardSheetTarget";
import { useTVCardActions } from "../../components/cards/actions/useTVCardActions";
import { useDetailFocus } from "../../platform/tvos/screens/detail";
import { DetailView } from "../../redesign/screens/detail/DetailView";
import { RedesignScreen } from "../screen/RedesignScreen";
import { useRedesignScreen } from "../screen/useRedesignScreen";
import { ActionSheetRedesign } from "../sheet/ActionSheetRedesign";
import { useTitleRequests } from "../vigie/useTitleRequests";
import { useSeriesGapTabs } from "../vigie/useSeriesGapTabs";
import { CollectionWallRedesign } from "./CollectionWallRedesign";
import { useDetailActions } from "./useDetailActions";
import { usePerfReady } from "../../platform/perf";
import { useDetailModel, type DetailModel } from "./useDetailModel";

type Props = NativeStackScreenProps<RootStackParamList, "MediaDetail">;

/**
 * La fiche d'un film, d'une série ou d'un épisode (Apple TV, Android TV) :
 * `DetailView` sur les hooks de l'app.
 *
 * Une page poussée AVEC la barre, sans entrée allumée (`DETAIL_RAIL_KEY`) :
 * GAUCHE y mène, Retour recule, barre ouverte ou non. Le focus — décidé par
 * tv-core (`focus/detailFocus.ts`), posé par `platform/tvos/screens/detail.ts` :
 * l'entrée sur Lecture (sinon la bande-annonce, sinon Ma liste), « Réessayer »
 * en erreur ; le retour du lecteur, de la bande-annonce ou d'une autre fiche
 * sur le dernier élément ; la pilule de lecture perdue sous le focus rend la
 * main à l'entrée suivante.
 *
 * Une série incomplète montre ses saisons manquantes au bout des pastilles
 * (`useSeriesGapTabs`, garde ouverte) : leur « + » ouvre le volet des saisons.
 */

/** L'entrée de la fiche : l'état de la vue, mis dans les mots de la règle. */
function entryKeyOf({ props }: DetailModel): string | null {
  const actions = props.actions;
  return detailEntryKey({
    error: !!props.error,
    ready: !!props.header && !!actions,
    play: !!actions?.play,
    trailer: !!actions?.trailer,
  });
}

/** La route d'un titre : sa fiche ; une collection, son mur d'affiches. */
export function MediaDetailRedesign(props: Props) {
  const { data: item } = useMediaItem(props.route.params.itemId);
  return item?.Type === "BoxSet" ? <CollectionWallRedesign item={item} /> : <Fiche {...props} />;
}

function Fiche({ route }: Props) {
  // Demander un volet absent de la collection, une saison manquante — rien tant que la garde est fermée.
  const requests = useTitleRequests();
  const model = useDetailModel(route.params.itemId, requests?.gate ?? null, route.params.seasonId);
  const { item } = model;
  const gapTabs = useSeriesGapTabs(requests, item);
  const shown = model.props.episodes;
  const episodes = useMemo(
    () => (shown && gapTabs.missing ? { ...shown, missing: gapTabs.missing } : shown),
    [shown, gapTabs.missing],
  );
  const cardActions = useTVCardActions();
  const [rating, setRating] = useState(false);
  const openRating = useCallback(() => setRating(true), []);
  const closeRating = useCallback(() => setRating(false), []);
  const callbacks = useDetailActions({
    model,
    openLandscapeSheet: cardActions.openLandscape,
    openPosterSheet: cardActions.openPoster,
    openRating,
    cardItemOf: model.cards.itemOf,
    requests,
  });

  const entryKey = entryKeyOf(model);
  const screen = useRedesignScreen({ railKey: DETAIL_RAIL_KEY, entryKey });
  // Le mode de mesure (Android TV, éteint par défaut) : la fiche est prête.
  usePerfReady("fiche", !!model.props.header && !!model.props.actions);
  useDetailFocus(screen.focus, {
    entryKey,
    seasonIds: shown?.title === undefined ? shown?.seasons.map((season) => season.id) ?? [] : [],
    selectedSeasonId: shown?.selectedSeasonId,
    episodeCount: shown?.episodes?.length ?? 0,
    anchorIndex: shown?.anchorIndex,
    hasPlay: !!model.props.actions?.play,
  });

  // « Noter » : la note seule. La note d'un épisode est la sienne (vignette),
  // celle d'un film ou d'une série l'affiche.
  const ratingTarget = useMemo<CardSheetTarget | null>(
    () => (item ? { kind: "media", item, variant: rateTargetVariant(item.Type ?? "") } : null),
    [item],
  );

  return (
    <RedesignScreen screen={screen}>
      <DetailView nav={screen.nav} {...model.props} episodes={episodes} {...callbacks} onRequestSeason={gapTabs.onRequestSeason} />
      {cardActions.sheet}
      {requests?.overlay}
      {rating && ratingTarget ? <ActionSheetRedesign target={ratingTarget} mode="rate" onClose={closeRating} /> : null}
    </RedesignScreen>
  );
}
