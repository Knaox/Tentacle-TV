import { useCallback, useEffect, useMemo, useRef } from "react";
import { useTranslation } from "react-i18next";
import type { NativeStackScreenProps } from "@react-navigation/native-stack";
import { useJellyfinClient, useRecoCardHold, useRecoLive, useSendRecoFeedback, useTentacleConfig } from "@tentacle-tv/api-client";
import { cardPressOf, forYouEntryKey, holdPanelOf, STRIP_ROW, type RowTitle } from "@tentacle-tv/tv-core";
import type { CardModel } from "../../redesign/cards/cardTypes";
import { ForYouView } from "../../redesign/screens/forYou/ForYouView";
import type { StatusPanelProps } from "../../redesign/screens/shared/StatusPanel";
import { useTVCardActions } from "../../components/cards/actions/useTVCardActions";
import { useFocusStore } from "../../platform/tvos/focus/focusStore";
import { useSectionHead } from "../../platform/tvos/focus/sectionEntry";
import { useTitleFollow, useTitleRows } from "../../platform/tvos/focus/useTitleFollow";
import type { RootStackParamList } from "../../navigation/types";
import { SCENE_BACKDROP_WIDTH, backdropUriOf } from "../cards/cardArtwork";
import { sceneModelOf, stripItemOf, useStripPixels } from "../hero/heroModel";
import { rowTitleOf } from "../cards/rowTitle";
import { useStripIndex } from "../hero/useStripIndex";
import { prefetchImage } from "../home/heroImageReady";
import { recoLeadOf } from "../reco/recoLead";
import { useRecoFilter } from "../reco/useRecoFilter";
import { RedesignScreen } from "../screen/RedesignScreen";
import { useRedesignScreen } from "../screen/useRedesignScreen";
import type { AbsentTitle } from "../vigie/absentTitle";
import { useAskedHold } from "../vigie/useAskedHold";
import { useTitleRequests } from "../vigie/useTitleRequests";
import { useForYouModels, type SceneTitle } from "./useForYouModels";
import { useTimeBudget } from "./useTimeBudget";

const NO_TITLES: readonly SceneTitle[] = [];

/** La clé de la puce du filtre de plateformes (`ForYouView`). */
const FOR_YOU_FILTER_KEY = "filter:remove";

type Props = NativeStackScreenProps<RootStackParamList, "Recommendations">;

/**
 * « Pour vous » refondu (Apple TV) : `ForYouView` sur LA page de
 * recommandations du compte. En tête, la scène de cinq suggestions, chacune avec
 * son pourcentage et sa raison (`recoLeadOf`) ; « Combien de temps avez-vous ? »
 * (`useTimeBudget`) ; la ligne d'état quand le moteur est désactivé ou démarre à
 * froid ; puis les étagères, la raison de chaque titre dans sa carte ouverte. La
 * première porte la pastille du filtre de plateformes, qu'un appui retire.
 *
 * OK ouvre la fiche, l'appui long la feuille d'actions (variante reco) — le
 * titre jugé quitte « Pour vous » à sa fermeture (`useTVCardActions`).
 *
 * Garde Vigie ouverte, un titre HORS bibliothèque se demande à OK (un film
 * d'un geste, une série par la feuille de ses saisons — `useTitleRequests`),
 * et l'appui maintenu ouvre son panneau, avec « Ne plus me proposer ». Sa
 * carte est tenue tant qu'une de ses feuilles est ouverte, et, demandé d'un OK,
 * tant que le focus est dans sa rangée (`useAskedHold`) : jamais sous le focus.
 */
export function ForYouRedesign({ navigation }: Props) {
  const { t, i18n } = useTranslation();
  const { t: tReco } = useTranslation("reco");
  const language = i18n.language;
  const { storage } = useTentacleConfig();
  const client = useJellyfinClient();
  useRecoLive({ token: storage.getItem("tentacle_token") });

  const requests = useTitleRequests();
  const models = useForYouModels(requests?.gate ?? null);
  useRecoCardHold(requests?.heldKey ?? null);
  const { mutate: sendFeedback } = useSendRecoFeedback();
  const { filter, removeFilter } = useRecoFilter();

  const focus = useFocusStore();
  // La page se recalcule pendant qu'on la regarde : le focus suit un titre, jamais une place.
  const follow = useTitleFollow(focus);
  const askedHold = useAskedHold(focus);
  // La scène attend ses titres : au premier affichage la page se dit en chargement ; ensuite, une
  // page recalculée garde la scène d'avant le temps que la nouvelle arrive.
  const lastScene = useRef<readonly SceneTitle[] | null>(null);
  if (models.scene) lastScene.current = models.scene;
  const scene = lastScene.current;
  const titles = scene ?? NO_TITLES;
  const stripTitles = useMemo(() => titles.map(({ item }) => rowTitleOf(item)), [titles]);
  const index = useStripIndex(focus, stripTitles, follow);
  const pixels = useStripPixels();
  const strip = useMemo(() => titles.map(({ item }) => stripItemOf(client, item, false, pixels)), [titles, client, pixels]);
  const current = titles[index];
  const hero = useMemo(
    () =>
      current
        ? sceneModelOf(client, t, { item: current.item, art: current.item, reason: recoLeadOf(current.reco, tReco, language), press: "detail", strip, index, language })
        : null,
    [client, t, tReco, language, current, strip, index],
  );
  // Les fonds en cache avant leur tour : le fondu n'attend pas le réseau.
  useEffect(() => {
    for (const { item } of titles) {
      const uri = backdropUriOf(client, item, SCENE_BACKDROP_WIDTH);
      if (uri) void prefetchImage(uri);
    }
  }, [titles, client]);
  const time = useTimeBudget(focus, models.suggested);

  const status = useMemo<StatusPanelProps | null>(() => {
    if (models.isError) {
      return {
        kind: "error",
        title: t("reco:loadError"),
        message: t("reco:tvErrorHint"),
        primary: { label: t("common:retry"), icon: "refresh", onPress: models.refetch },
      };
    }
    if (models.loading || !scene) return { kind: "loading", title: t("common:loading") };
    if (models.notice === "preparing") return { kind: "loading", title: t("reco:tvPreparingTitle"), message: t("reco:generatingHint") };
    // Sans clé TMDB, « vos premiers visionnages nourriront cette page » serait faux.
    if (models.empty && models.notice === "tmdbOff") {
      return { kind: "empty", title: t("reco:tvTmdbOffTitle"), message: `${t("reco:tmdbOffText")} ${t("reco:tmdbOffDeviceHint")}` };
    }
    if (models.empty) return { kind: "empty", title: t("reco:tvEmptyTitle"), message: t("reco:tvEmpty") };
    return null;
  }, [models.isError, models.loading, scene, models.notice, models.empty, models.refetch, t]);

  const notice = useMemo(
    () =>
      models.notice === "tmdbOff"
        ? { kind: "disabled" as const, text: `${t("reco:tmdbOffText")} ${t("reco:tmdbOffDeviceHint")}` }
        : models.notice === "disabled"
        ? { kind: "disabled" as const, text: t("reco:tvDisabledHint") }
        : models.notice === "cold"
          ? { kind: "cold" as const, text: t("reco:tvColdHint") }
          : null,
    [models.notice, t],
  );

  const firstShelf = models.shelves[0];
  const entryKey = forYouEntryKey({ status: status ? { withAction: !!status.primary } : null, hasHero: hero !== null, firstShelfKey: firstShelf?.key ?? null });
  // Ses étagères reviennent au début : hors de l'écran, et par Retour.
  const screen = useRedesignScreen({ railKey: "Recommendations", entryKey, focus, rewindRows: true, follow });
  useTitleRows(focus, follow, useMemo(() => {
    const rows = models.shelves.map(({ key, cards }) => [key, cards.map(({ id }) => ({ id }))] as const);
    return new Map<string, readonly RowTitle[]>([[STRIP_ROW, stripTitles], ...rows]);
  }, [models.shelves, stripTitles]), screen.rows);
  // HAUT depuis la 1re carte de la 1re étagère : la puce du filtre, où qu'elle soit (décision du 17/10).
  useSectionHead(focus, firstShelf ? `section:${firstShelf.key}` : null, filter ? FOR_YOU_FILTER_KEY : null);

  const detail = useCallback((itemId: string) => navigation.navigate("MediaDetail", { itemId }), [navigation]);
  const cardActions = useTVCardActions();
  const { openReco } = cardActions;
  const { openPoster } = cardActions;
  // Des gestes stables qui lisent l'état du moment.
  const live = useRef(titles);
  live.current = titles;
  // OK sur une vignette : la fiche (tv-core `cardPress`, surface « hero ») — la scène de « Pour
  // vous » n'a que des titres de la bibliothèque.
  const onPressHero = useCallback((at: number) => {
    const item = live.current[at]?.item;
    if (item && cardPressOf({ surface: "hero", fromResume: false, reco: true }) === "detail") detail(item.Id);
  }, [detail]);
  // OK maintenu : le grand panneau d'une recommandation (tv-core `cardHold`).
  const onLongPressHero = useCallback((at: number) => {
    const reco = live.current[at]?.reco;
    if (reco && holdPanelOf({ surface: "hero", fromResume: false, reco: true })?.kind === "reco") openReco(reco);
  }, [openReco]);
  // Une affiche de « Combien de temps avez-vous ? » : une grille comme une autre.
  const { itemAt } = time;
  const onPressPick = useCallback((at: number) => {
    const item = itemAt(at);
    if (item && cardPressOf({ surface: "grid" }) === "detail") detail(item.Type === "Episode" ? item.SeriesId ?? item.Id : item.Id);
  }, [itemAt, detail]);
  const onLongPressPick = useCallback((at: number) => {
    const item = itemAt(at);
    if (item && holdPanelOf({ surface: "grid" })?.kind === "media") openPoster(item);
  }, [itemAt, openPoster]);

  const { targetOf } = models;
  const openRequest = requests?.open;
  const holdRequest = requests?.hold;
  const onPressCard = useCallback(
    (shelfKey: string, card: CardModel) => {
      const target = targetOf(shelfKey, card.id);
      if (!target) return;
      // OK : la fiche de son item, ou la demande d'un titre absent (tv-core `cards/cardPress`).
      const press = cardPressOf({ surface: "forYou", absent: target.absent !== undefined });
      if (press === "detail" && target.item) detail(target.item.Id);
      else if (press === "request" && target.absent) {
        askedHold(shelfKey, target.absent.key);
        openRequest?.(target.absent);
      }
    },
    [targetOf, detail, openRequest, askedHold],
  );
  const dismiss = useCallback(
    (title: AbsentTitle) => sendFeedback({ itemKey: title.key, action: "dismissed" }),
    [sendFeedback],
  );
  const onLongPressCard = useCallback(
    (shelfKey: string, card: CardModel) => {
      const target = targetOf(shelfKey, card.id);
      if (!target) return;
      // Le panneau d'une reco, ou celui d'un titre absent qui garde le refus (tv-core `cards/cardHold`).
      const panel = holdPanelOf({ surface: "forYou", absent: target.absent !== undefined });
      if (panel?.kind === "reco") openReco(target.reco);
      else if (panel?.kind === "absent" && target.absent) {
        askedHold(shelfKey, target.absent.key);
        holdRequest?.(target.absent, panel.dismiss ? { onDismiss: dismiss } : undefined);
      }
    },
    [targetOf, openReco, holdRequest, dismiss, askedHold],
  );

  return (
    <RedesignScreen screen={screen}>
      <ForYouView
        nav={screen.nav}
        hero={hero}
        notice={notice}
        time={time.model}
        shelves={models.shelves}
        filter={filter}
        status={status}
        onPressHero={onPressHero}
        onLongPressHero={onLongPressHero}
        onPressPick={onPressPick}
        onLongPressPick={onLongPressPick}
        onRemoveFilter={removeFilter}
        onPressCard={onPressCard}
        onLongPressCard={onLongPressCard}
      />
      {cardActions.sheet}
      {requests?.overlay}
    </RedesignScreen>
  );
}
