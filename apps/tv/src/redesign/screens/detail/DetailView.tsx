import { memo, useCallback, useMemo, useState } from "react";
import { StyleSheet } from "react-native";
import Animated, { useAnimatedRef, useAnimatedScrollHandler, useSharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { FocusSection, type FocusSectionReveal } from "../../focus/FocusSection";
import { SCENE_DRIFT } from "../../hero/sceneMotion";
import { ArrivalPage } from "../../motion/ArrivalPage";
import { openingPalette } from "../../motion/flight";
import { PageBody } from "../../motion/PageBody";
import { NavRail, type NavRailProps } from "../../nav/NavRail";
import { RowStageProvider } from "../../rows/rowStage";
import { skinOfPalette } from "../../skin/artworkSkin";
import type { Skin } from "../../skin/skin";
import { SkinProvider, useSkin } from "../../skin/SkinProvider";
import { StatusPanel } from "../shared/StatusPanel";
import { DetailHeader } from "./DetailHeader";
import { DETAIL_LEFT, SCENE_HEIGHT, SCENE_HEIGHT_SHORT } from "./detailLayout";
import { DETAIL_POSTER_PLACE, detailArtBox, DetailScene, DetailVeil } from "./DetailScene";
import { SectionStage } from "./DetailSection";
import { DetailSections, planOf, type DetailSectionsProps } from "./DetailSections";
import { DetailSkeleton } from "./DetailSkeleton";
import { DetailStage } from "./DetailStage";
import { DetailTopFade } from "./DetailTopFade";
import type { DetailActionsModel, DetailHeaderModel } from "./detailTypes";
import { useSectionAnchors } from "./useSectionAnchors";

/**
 * La fiche d'un film, d'une série ou d'un épisode (artefact « Mue TV », pages
 * 29 à 34) : la barre à gauche, aucune croix, la page dans la COULEUR du titre
 * (`skin`). Au premier écran, son image plein cadre sous un seul voile — sans
 * fond, son affiche à droite —, et à son pied le titre en géant, les infos, le
 * résumé, les boutons ; l'affiche de la carte qu'on vient d'ouvrir y devient
 * cette image, et y retourne (`ArrivalPage`) ; en descendant, un bloc après l'autre, ancré au même
 * endroit, l'image éteinte.
 *
 * États : chargement (`header` nul : squelette immobile), erreur (`error` :
 * le panneau, Réessayer), fiche.
 *
 * Contrat — tout arrive résolu :
 * - `header`, `backdropUri`, `posterUri`, `skin` : `useMediaItem` (et la série
 *   d'un épisode), `skinOfArtwork` ;
 * - `actions` : `useCardToggles`, `useCardRatingTarget`,
 *   `useSeriesWatchState`, `useItemTrailer` ;
 * - `episodes` : `useSeasonBrowser` ; `credits` : `People` et `Studios` ;
 * - `extras` : `useFicheExtras` ; `saga` : `useSagaView` ; `similar` :
 *   `useSimilarItems` ; `complete` : tous ont répondu.
 *
 * Sections (`FocusSection` : HAUT / BAS vers la voisine, au plus proche) :
 * `detail:header` (la page remonte tout en haut), `detail:seasons`,
 * `detail:episodes`, `detail:extras`, `detail:saga`, `detail:similar`.
 * Éléments : `detail:*` (en-tête), `season:<i>`, `episode:<i>`, `extra:<i>`,
 * `saga:<i>`, `similar:<i>`, `status:primary` (erreur).
 */

export interface DetailViewProps extends Omit<DetailSectionsProps, "onSectionLayout"> {
  nav: NavRailProps;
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
  /** Chaque section a répondu : la fiche sait si le générique ferme la page. */
  complete?: boolean;
  /** Erreur : le panneau remplace la fiche. */
  error?: { title: string; message?: string } | null;
}

/** L'en-tête se montre la page tout en haut. */
const HEADER_REVEAL: FocusSectionReveal = { mode: "start" };

export const DetailView = memo(function DetailView({ skin, ...page }: DetailViewProps) {
  // Avant ses données, la page est déjà dans la couleur de la carte qu'on vient d'ouvrir.
  const [opening] = useState(openingSkin);
  return (
    <SkinProvider skin={page.header || page.error ? skin : opening ?? skin}>
      <DetailPage {...page} />
    </SkinProvider>
  );
});

function openingSkin(): Skin | null {
  const palette = openingPalette();
  return palette ? skinOfPalette(palette) : null;
}

/** Où se pose l'image qui s'envole de la carte : le fond du titre, ou son affiche à droite. */
const WIDE_ART = detailArtBox(false, SCENE_HEIGHT);
const TALL_ART = detailArtBox(true, SCENE_HEIGHT);
/** Son voile, qui vole avec elle. */
const WIDE_VEIL = <DetailVeil tall={false} height={SCENE_HEIGHT} />;
const TALL_VEIL = <DetailVeil tall height={SCENE_HEIGHT} />;

function DetailPage({ nav, ...props }: Omit<DetailViewProps, "skin">) {
  const { header, error, backdropUri, posterUri, onRetry } = props;
  const { t } = useTranslation();
  const { bg } = useSkin();
  const tall = !backdropUri && !!posterUri;
  return (
    <ArrivalPage ground={bg} imageUri={backdropUri ?? posterUri} art={tall ? TALL_ART : WIDE_ART} imagePlace={tall ? DETAIL_POSTER_PLACE : undefined} drift={tall ? null : SCENE_DRIFT} veil={tall ? TALL_VEIL : WIDE_VEIL}>
      <PageBody pushed={nav.expanded}>
        {error ? (
          <StatusPanel
            kind="error"
            title={error.title}
            message={error.message}
            primary={{ label: t("common:retry"), icon: "refresh", onPress: onRetry }}
          />
        ) : header ? (
          <Fiche {...props} header={header} />
        ) : (
          <DetailSkeleton />
        )}
      </PageBody>
      <NavRail {...nav} />
    </ArrivalPage>
  );
}

function Fiche({ header, actions, backdropUri, posterUri, showTrailerHint, showMetadataHint, complete, ...rest }: Omit<DetailViewProps, "nav" | "skin" | "header"> & { header: DetailHeaderModel }) {
  const { onPlay, onTrailer, onToggleWatchlist, onToggleFavorite, onToggleWatched, onRate, onOpenSeries, ...sections } = rest;
  const { bg } = useSkin();
  const scrollY = useSharedValue(0);
  const scrollRef = useAnimatedRef<Animated.ScrollView>();
  const onScroll = useAnimatedScrollHandler((event) => {
    scrollY.value = event.contentOffset.y;
  });
  const scrollTo = useCallback((y: number, animated: boolean) => scrollRef.current?.scrollTo({ y, animated }), [scrollRef]);
  const { onSectionLayout, tail } = useSectionAnchors(scrollTo);
  const { episodes, credits, extras, saga, similar } = sections;
  // Rien de focalisable sous le générique : la scène se tasse, et il se lit sans descendre.
  const short = useMemo(
    () => complete === true && !episodes && planOf({ episodes, credits, extras, saga, similar }).creditsLast,
    [complete, episodes, credits, extras, saga, similar],
  );
  const height = short ? SCENE_HEIGHT_SHORT : SCENE_HEIGHT;
  return (
    <DetailStage>
      <Animated.ScrollView
        ref={scrollRef}
        onScroll={onScroll}
        scrollEventThrottle={16}
        showsVerticalScrollIndicator={false}
        style={styles.fill}
        contentContainerStyle={{ paddingBottom: tail }}
      >
        {/* L'image est DANS la page, sous le premier écran : elle s'en va avec lui. */}
        <DetailScene uri={backdropUri} posterUri={posterUri} height={height} scrollY={scrollY} />
        <FocusSection focusKey="detail:header" reveal={HEADER_REVEAL} style={[styles.hero, { height }]}>
          <DetailHeader
            header={header}
            actions={actions}
            narrow={!backdropUri}
            short={short}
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
      <DetailTopFade scrollY={scrollY} color={bg} />
    </DetailStage>
  );
}

const styles = StyleSheet.create({
  fill: { flex: 1 },
  // Le premier écran : l'en-tête posé au pied de l'image.
  hero: { justifyContent: "flex-end", paddingLeft: DETAIL_LEFT },
});
