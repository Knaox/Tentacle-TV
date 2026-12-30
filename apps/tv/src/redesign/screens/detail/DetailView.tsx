import { memo, useCallback } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedRef, useAnimatedScrollHandler, useSharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { BACK_BUTTON_SIZE, BACK_TOP, BackButton } from "../../controls/BackButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { FocusSection, type FocusSectionReveal } from "../../focus/FocusSection";
import { RowStageProvider } from "../../rows/rowStage";
import { SceneArt } from "../../scene/SceneArt";
import type { Skin } from "../../skin/skin";
import { SkinProvider, useSkin } from "../../skin/SkinProvider";
import { StatusPanel } from "../shared/StatusPanel";
import { DetailHeader } from "./DetailHeader";
import { DETAIL_LEFT, SectionStage } from "./DetailSection";
import { DetailSections, type DetailSectionsProps } from "./DetailSections";
import { DetailSkeleton } from "./DetailSkeleton";
import { DetailTopFade } from "./DetailTopFade";
import type { DetailActionsModel, DetailHeaderModel } from "./detailTypes";
import { useSectionAnchors } from "./useSectionAnchors";

/**
 * La fiche d'un film, d'une série, d'un épisode ou d'une collection : la page
 * est dans la COULEUR du titre (`skin`). Au premier écran, son image plein
 * cadre sous un seul voile (`SceneArt`) — sans image de fond, son affiche
 * calée à droite —, et à son pied le logo ou le titre en géant, les faits, le
 * résumé, les actions ; en descendant, les sections — la page s'y ancre une à
 * une, et l'image s'en va avec le premier écran, fondue dans la page.
 *
 * États : chargement (`header` nul : squelette immobile), erreur (`error` :
 * le panneau, Réessayer), fiche. Dans les trois, la croix Retour (`onBack`)
 * en haut à gauche, sur la colonne du contenu — elle défile avec la page.
 *
 * Contrat — tout arrive résolu, et les hooks existants le fourniront :
 * - `header`, `backdropUri`, `posterUri`, `skin` : `useMediaItem` (et la
 *   série d'un épisode), `extractMediaQuality`, `skinOfArtwork`, la note
 *   perso par `useCardRatingTarget` ;
 * - `actions` : `useCardToggles`, `useCardRatingTarget`,
 *   `useSeriesWatchState` (« Reprendre S2 · E5 »), `useItemTrailer` ;
 * - `showTrailerHint` : `useTrailerHint().show` ;
 * - `episodes` : `useSeasonBrowser` + `useSeriesWatchState` (badges) ;
 * - `cast` / `crew` : `People` et `Studios` de l'item ;
 * - `extras` : `useItemExtras` + `useRemoteTrailers` → `buildExtraEntries` ;
 * - `saga` : `useSagaView` → `sagaTitle` / `sagaSummary` / `sagaLabel` ;
 * - `similar` : `useSimilarItems` ; `collection` : `useCollectionItems` —
 *   cartes par `resolveCardMarkers`.
 *
 * Groupe de focus (`FocusGroup`, lié par le câblage) : `detail:top` (la
 * bande de la croix, pleine largeur). Sections (`FocusSection` : HAUT / BAS
 * vers la voisine, au plus proche) : `detail:header` (le premier écran — la
 * page remonte tout en haut), `detail:seasons`, `detail:episodes`,
 * `detail:cast`, `detail:extras`, `detail:saga`, `detail:collection`,
 * `detail:similar` (la page s'ancre sur leur `DetailSection`).
 * Éléments : `detail:back` (la croix), `detail:*` (en-tête), `season:<i>`,
 * `episode:<i>`, `cast:<i>`, `extra:<i>`, `saga:<i>`, `collection:<i>`,
 * `similar:<i>`, `status:primary` (erreur).
 */

export interface DetailViewProps extends Omit<DetailSectionsProps, "onSectionLayout"> {
  /** `null` : la fiche se charge. */
  header: DetailHeaderModel | null;
  actions?: DetailActionsModel;
  /** L'image plein cadre : le fond de l'œuvre (1920 × 1080), l'image d'un épisode. */
  backdropUri?: string;
  /** L'affiche, calée à droite quand le titre n'a aucune image de fond. */
  posterUri?: string;
  /** La couleur du titre, tirée de son empreinte (`skinOfArtwork`). */
  skin: Skin;
  showTrailerHint?: boolean;
  /** Le titre manque de métadonnées (`lacksMetadata`) : la phrase de l'en-tête. */
  showMetadataHint?: boolean;
  /** Erreur : le panneau remplace la fiche. */
  error?: { title: string; message?: string } | null;
}

/** Le premier écran, jusqu'à la section suivante : elle n'y montre que son
 *  titre, au pied — jamais un bout de rangée coupé par le bord. */
const SCENE_HEIGHT = 956;
/** Sous les actions : la ligne où un rond dit ce qu'il fait. */
const HERO_FOOT = 30;
/** La bande de la croix, en haut de la page. */
const BAR_HEIGHT = BACK_TOP + BACK_BUTTON_SIZE;
/** L'en-tête se montre la page tout en haut. */
const HEADER_REVEAL: FocusSectionReveal = { mode: "start" };

export const DetailView = memo(function DetailView({ skin, ...page }: DetailViewProps) {
  return (
    <SkinProvider skin={skin}>
      <DetailPage {...page} skin={skin} />
    </SkinProvider>
  );
});

function DetailPage({
  header,
  actions,
  backdropUri,
  posterUri,
  skin,
  showTrailerHint,
  showMetadataHint,
  error,
  onPlay,
  onTrailer,
  onToggleWatchlist,
  onToggleFavorite,
  onToggleWatched,
  onRate,
  onOpenSeries,
  onRetry,
  onBack,
  ...sections
}: DetailViewProps) {
  const { t } = useTranslation();
  const { bg } = useSkin();
  const scrollY = useSharedValue(0);
  const scrollRef = useAnimatedRef<Animated.ScrollView>();
  const onScroll = useAnimatedScrollHandler((event) => {
    scrollY.value = event.contentOffset.y;
  });
  const scrollTo = useCallback(
    (y: number, animated: boolean) => scrollRef.current?.scrollTo({ y, animated }),
    [scrollRef],
  );
  const { onSectionLayout, tail } = useSectionAnchors(scrollTo);
  // La croix, au-dessus de la colonne du contenu ; sa bande couvre toute la
  // largeur (le câblage y pose le guide qui mène HAUT jusqu'à elle). Dans la
  // page, elle précède l'en-tête sans le chevaucher ; sur l'écran fixe
  // (chargement, erreur), elle se pose au même endroit.
  const backBar = (fixed: boolean) =>
    onBack ? (
      <FocusGroup focusKey="detail:top" style={[styles.backBar, fixed && styles.backBarFixed]}>
        <BackButton focusKey="detail:back" onPress={onBack} />
      </FocusGroup>
    ) : null;

  let body;
  if (error) {
    body = (
      <StatusPanel
        kind="error"
        title={error.title}
        message={error.message}
        primary={{ label: t("common:retry"), icon: "refresh", onPress: onRetry }}
        inset={0}
      />
    );
  } else if (!header) {
    body = <DetailSkeleton />;
  } else {
    body = (
      <>
        <Animated.ScrollView
          ref={scrollRef}
          onScroll={onScroll}
          scrollEventThrottle={16}
          showsVerticalScrollIndicator={false}
          style={styles.fill}
          contentContainerStyle={{ paddingBottom: tail }}
        >
          {/* L'image est DANS la page, sous le premier écran : elle s'en va avec lui. */}
          <View pointerEvents="none" style={styles.scene}>
            <SceneArt uri={backdropUri} posterUri={posterUri} skin={skin} height={SCENE_HEIGHT} />
          </View>
          {backBar(false)}
          <FocusSection focusKey="detail:header" reveal={HEADER_REVEAL} style={onBack ? styles.heroUnderBar : styles.hero}>
            <DetailHeader
              header={header}
              actions={actions}
              narrow={!backdropUri && !!posterUri}
              showTrailerHint={showTrailerHint}
              showMetadataHint={showMetadataHint}
              onPlay={onPlay}
              onTrailer={onTrailer}
              onToggleWatchlist={onToggleWatchlist}
              onToggleFavorite={onToggleFavorite}
              onToggleWatched={onToggleWatched}
              onRate={onRate}
              onOpenSeries={onOpenSeries}
            />
          </FocusSection>
          {/* Les cartes des rangées montées par parts (Android TV, `rowStage`) :
              une section qui arrive ne fige plus la page le temps de ses cartes. */}
          <RowStageProvider>
            <SectionStage>
              <DetailSections {...sections} onSectionLayout={onSectionLayout} />
            </SectionStage>
          </RowStageProvider>
        </Animated.ScrollView>
        <DetailTopFade scrollY={scrollY} />
      </>
    );
  }

  return (
    <View style={[styles.fill, { backgroundColor: bg }]}>
      {body}
      {header && !error ? null : backBar(true)}
    </View>
  );
}

const styles = StyleSheet.create({
  fill: { flex: 1 },
  scene: { position: "absolute", top: 0, left: 0, right: 0, height: SCENE_HEIGHT },
  // Le premier écran : l'en-tête posé au pied de l'image. Sous les actions,
  // la place de ce qu'un rond dit au focus.
  hero: { minHeight: SCENE_HEIGHT, justifyContent: "flex-end", paddingLeft: DETAIL_LEFT, paddingTop: 140, paddingBottom: HERO_FOOT },
  // Le même premier écran, sous la bande de la croix : rien ne bouge.
  heroUnderBar: {
    minHeight: SCENE_HEIGHT - BAR_HEIGHT,
    justifyContent: "flex-end",
    paddingLeft: DETAIL_LEFT,
    paddingTop: 140 - BAR_HEIGHT,
    paddingBottom: HERO_FOOT,
  },
  backBar: { height: BAR_HEIGHT, paddingTop: BACK_TOP, paddingLeft: DETAIL_LEFT, flexDirection: "row", alignItems: "flex-start" },
  backBarFixed: { position: "absolute", top: 0, left: 0, right: 0 },
});
