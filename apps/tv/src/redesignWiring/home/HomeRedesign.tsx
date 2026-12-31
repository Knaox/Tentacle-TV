import { useCallback, useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { NativeStackScreenProps } from "@react-navigation/native-stack";
import { useQueryClient } from "@tanstack/react-query";
import { useFeaturedItems, useJellyfinOutage, useLibraries, useRecoCardHold, useResumeItems, useSendRecoFeedback } from "@tentacle-tv/api-client";
import { connectivityCaseOf, connectivityCopy, latestAdditionsSeasonId, type MediaItem } from "@tentacle-tv/shared";
import { homeEntryKey, homeLoading, STRIP_ROW, type RowTitle, type TitleRows } from "@tentacle-tv/tv-core";
import type { CardModel } from "../../redesign/cards/cardTypes";
import { HomeView } from "../../redesign/screens/home/HomeView";
import type { StatusPanelProps } from "../../redesign/screens/shared/StatusPanel";
import { useUnpairDevice } from "../../hooks/useUnpairDevice";
import { useServerReachability } from "../../hooks/serverReachability";
import { useTVCardActions } from "../../components/cards/actions/useTVCardActions";
import { useTVHomeRows } from "../../components/home/useTVHomeRows";
import { useRecoFilterChipRow } from "../../components/reco/useRecoFilterChipRow";
import { useHomeLifecycle } from "../../hooks/useHomeLifecycle";
import type { RootStackParamList } from "../../navigation/types";
import { useRecoFilter } from "../reco/useRecoFilter";
import { useFocusStore } from "../../platform/tvos/focus/focusStore";
import { useSectionHead } from "../../platform/tvos/focus/sectionEntry";
import { useTitleFollow, useTitleRows } from "../../platform/tvos/focus/useTitleFollow";
import { usePerfReady } from "../../platform/perf";
import { rowTitleOf } from "../cards/rowTitle";
import { RedesignScreen } from "../screen/RedesignScreen";
import type { AbsentTitle } from "../vigie/absentTitle";
import { useAskedHold } from "../vigie/useAskedHold";
import { useTitleRequests } from "../vigie/useTitleRequests";
import { useRedesignScreen } from "../screen/useRedesignScreen";
import { useHomeHero } from "./useHomeHero";
import { useHomeRowModels, type HomeRowsModel } from "./useHomeRowModels";
import { useArrivalQuiet } from "./useArrivalQuiet";
import { useReportScreenToBootIntro } from "@tentacle-tv/brand-intro-native";

type Props = NativeStackScreenProps<RootStackParamList, "Home">;

/** La clé de la pastille du filtre de plateformes (`HomeView`). */
const HOME_FILTER_KEY = "filter:remove";

/** Les titres de la page, rangée par rangée, la bande comprise. */
function titlesOf(strip: readonly RowTitle[], { rows, targetOf }: HomeRowsModel): TitleRows {
  const titles = new Map<string, readonly RowTitle[]>([[STRIP_ROW, strip]]);
  for (const { key, cards } of rows) {
    titles.set(key, cards.map((card) => {
      const item = targetOf(key, card.id)?.item;
      return item ? rowTitleOf(item) : { id: card.id };
    }));
  }
  return titles;
}

/**
 * L'accueil refondu (Apple TV) : `HomeView`, alimentée par les mêmes données
 * que l'accueil actuel — héros (le mode du compte, gardé par le serveur),
 * rangées dans l'ordre de la mise en page du compte, pastille du filtre de
 * plateformes, lumière de l'œuvre focalisée — dans le cadre du socle
 * (`RedesignScreen` : navigation, Menu, focus d'entrée et de retour).
 *
 * OK : la lecture sur une reprise de la scène et sur une vignette d'épisode, la
 * fiche ailleurs. Appui long : la feuille d'actions, dans la variante de
 * la carte. Un titre recommandé HORS bibliothèque (garde Vigie ouverte) se
 * demande à OK ; son panneau garde « Ne plus me proposer », et sa carte est
 * tenue tant qu'une de ses feuilles est ouverte (comme dans « Pour vous »).
 */
export function HomeRedesign({ navigation, route }: Props) {
  const { t } = useTranslation();
  const queryClient = useQueryClient();
  const unpair = useUnpairDevice();
  useHomeLifecycle();

  const featuredQuery = useFeaturedItems();
  const librariesQuery = useLibraries();
  // La même lecture que la rangée « Reprendre » (cache commun) : une source du héros.
  const resumeQuery = useResumeItems();
  const requests = useTitleRequests();
  useRecoCardHold(requests?.heldKey ?? null);
  const { mutate: sendFeedback } = useSendRecoFeedback();
  const { rows: layout } = useTVHomeRows();
  const filterRowKey = useRecoFilterChipRow(layout);
  const { filter, removeFilter } = useRecoFilter();

  const play = useCallback((item: MediaItem) => navigation.navigate("Player", { itemId: item.Id }), [navigation]);
  // Une carte regroupée des « Derniers ajouts » ouvre la série sur la saison de son dernier ajout.
  const detail = useCallback(
    (item: MediaItem) => navigation.navigate("MediaDetail", { itemId: item.Id, seasonId: latestAdditionsSeasonId(item) }),
    [navigation],
  );

  const focus = useFocusStore();
  // Les listes changent d'ordre pendant qu'on regarde : le focus suit un titre, jamais une place.
  const follow = useTitleFollow(focus);
  const askedHold = useAskedHold(focus);
  const cardActions = useTVCardActions();
  const { openLandscape, openPoster, openReco } = cardActions;
  const sheet = useCallback(
    (item: MediaItem, variant: "landscape" | "poster") => (variant === "landscape" ? openLandscape(item) : openPoster(item)),
    [openLandscape, openPoster],
  );
  const hero = useHomeHero(focus, follow, { play, detail, sheet });
  const home = useHomeRowModels(requests?.gate ?? null, hero.showsResume);

  // L'état de l'écran d'abord : il décide de l'entrée du focus. L'accueil se
  // montre D'UN BLOC (tv-core `homeLoading`) : les sources du héros et les
  // bibliothèques ont répondu, le premier héros a son art — puis le héros en
  // haut, le focus sur sa lecture, sans page qui remonte.
  const failed = featuredQuery.isError && librariesQuery.isError;
  const settled = (query: { data?: unknown; isError: boolean }) => query.data !== undefined || query.isError;
  const loading = homeLoading({
    failed,
    featuredSettled: settled(featuredQuery),
    resumeSettled: settled(resumeQuery),
    librariesSettled: settled(librariesQuery),
    heroPending: hero.pending,
    heroImagePending: hero.imagePending,
  });
  const empty = !loading && !failed && featuredQuery.data?.length === 0 && home.rows.length === 0 && !home.resume?.length;
  // Le mode de mesure (Android TV, éteint par défaut) : l'accueil est prêt.
  usePerfReady("accueil", !loading && !failed);
  // L'ouverture du démarrage attend l'accueil d'un bloc pour allumer l'écran du poulpe dessus.
  useReportScreenToBootIntro("Home", failed ? "failed" : loading ? "loading" : "ready");
  const entryKey = homeEntryKey({ failed, loading, empty, hasHero: hero.hero !== null, firstRowKey: home.rows[0]?.key ?? null });

  // Ses rangées reviennent au début : hors de l'écran, au changement de page, et par Retour.
  const screen = useRedesignScreen({ railKey: "Home", entryKey, focus, rewindRows: true, follow });
  useTitleRows(focus, follow, useMemo(() => titlesOf(hero.titles, home), [hero.titles, home]), screen.rows);
  // La pastille du filtre, TÊTE de sa rangée comme dans « Pour vous » : BAS y mène à la première
  // carte, HAUT depuis elle à la pastille, où que la longueur du titre la pose.
  useSectionHead(focus, filter && filterRowKey ? `section:${filterRowKey}` : null, filter ? HOME_FILTER_KEY : null);

  const retry = useCallback(() => {
    void featuredQuery.refetch();
    void librariesQuery.refetch();
    void queryClient.invalidateQueries({ queryKey: ["resume-items"] });
    void queryClient.invalidateQueries({ queryKey: ["next-up"], exact: true });
  }, [featuredQuery, librariesQuery, queryClient]);
  // Rejumeler : le déjumelage commun, puis l'écran de jumelage.
  const reconnect = useCallback(() => unpair("home"), [unpair]);

  const quiet = useArrivalQuiet(route.params?.entrance === true);
  // Pourquoi l'accueil n'a pas pu se charger, dans les mots partagés : le
  // serveur (ou le réseau) d'après la sonde, Jellyfin d'après le serveur.
  const reachability = useServerReachability();
  const { phase: outagePhase } = useJellyfinOutage();
  const failCause = !reachability.reachable
    ? connectivityCaseOf(reachability.reason) ?? "server"
    : outagePhase === "outage" || outagePhase === "long" ? "jellyfin" : null;
  const status = useMemo<StatusPanelProps | null>(() => {
    if (failed) {
      return {
        kind: "error",
        title: failCause ? t(connectivityCopy(failCause).titleKey) : t("common:connectionError"),
        message: failCause ? t(connectivityCopy(failCause).hintKey) : t("common:offlineMessage"),
        primary: { label: t("common:retry"), icon: "refresh", onPress: retry },
        secondary: { label: t("common:reconnect"), icon: "logout", onPress: reconnect },
      };
    }
    if (loading) return quiet ? null : { kind: "loading", title: t("common:loading") };
    if (empty) return { kind: "empty", title: t("common:emptyLibrary"), message: t("common:emptyHomeHint") };
    return null;
  }, [failed, failCause, loading, empty, quiet, t, retry, reconnect]);

  const { targetOf } = home;
  const openRequest = requests?.open;
  const holdRequest = requests?.hold;
  const onPressCard = useCallback(
    (rowKey: string, card: CardModel) => {
      const target = targetOf(rowKey, card.id);
      if (!target) return;
      if (target.absent) {
        if (target.press !== "request") return;
        askedHold(rowKey, target.absent.key);
        openRequest?.(target.absent);
        return;
      }
      if (target.press === "play") play(target.item);
      else detail(target.item);
    },
    [targetOf, play, detail, openRequest, askedHold],
  );
  const dismiss = useCallback(
    (title: AbsentTitle) => sendFeedback({ itemKey: title.key, action: "dismissed" }),
    [sendFeedback],
  );
  const onLongPressCard = useCallback(
    (rowKey: string, card: CardModel) => {
      const target = targetOf(rowKey, card.id);
      if (!target?.panel) return;
      const { panel } = target;
      if (target.absent) {
        if (panel.kind !== "absent") return;
        askedHold(rowKey, target.absent.key);
        holdRequest?.(target.absent, panel.dismiss ? { onDismiss: dismiss } : undefined);
        return;
      }
      if (panel.kind === "media" && panel.variant === "landscape") openLandscape(target.item);
      else if (panel.kind === "reco" && target.reco) openReco(target.reco);
      else openPoster(target.item);
    },
    [targetOf, openLandscape, openPoster, openReco, holdRequest, dismiss, askedHold],
  );

  return (
    <RedesignScreen screen={screen}>
      <HomeView
        nav={screen.nav}
        hero={hero.hero}
        rows={home.rows}
        status={status}
        holdFocus={loading}
        filter={filter}
        filterRowKey={filterRowKey}
        onRemoveFilter={removeFilter}
        onPressHero={hero.onPress}
        onLongPressHero={hero.onLongPress}
        onPressCard={onPressCard}
        onLongPressCard={onLongPressCard}
      />
      {cardActions.sheet}
      {requests?.overlay}
    </RedesignScreen>
  );
}
