import { memo, useRef, type ReactNode } from "react";
import { Image, StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { TRAILER_CLOSE_KEY } from "@tentacle-tv/tv-core";
import { PillButton } from "../../controls/PillButton";
import { PageBody } from "../../motion/PageBody";
import { Presented } from "../../motion/Presented";
import { useExit } from "../../motion/useMotion";
import { SWAP_FLOOR } from "../../motion/useSwap";
import { SkinProvider } from "../../skin/SkinProvider";
import { OPENING_TEXT, OpeningScreen, OpeningWait } from "../player/OpeningScreen";
import { BufferingBadge } from "../player/PlaybackStatus";
import { SeekFlash } from "../player/SeekFlash";
import { SubtitleLayer } from "../player/SubtitleLayer";
import { FILM_GROUND, PLAYER_SKIN } from "../player/surfaces";
import { TrailerChrome, type TrailerChromeLabels } from "./TrailerChrome";
import { TrailerPanelSheet } from "./TrailerPanelSheet";
import type { SubtitleCue, TrailerPanelModel, TrailerTimeline, TrailerTools } from "./trailerTypes";

/**
 * La bande-annonce, plein écran : un lecteur ULTRA simplifié. La vidéo occupe
 * tout ; par-dessus, au pied (`TrailerChrome`), le titre de l'œuvre, la barre,
 * et une rangée : Lecture/Pause, [Sous-titres] [Qualité], « Voir la fiche ».
 *
 * Vue pure. Contrat :
 * - `video` : le lecteur, rendu par le câblage ; absent, l'image de l'œuvre
 *   en tient lieu. Monté DÈS le chargement, sous l'écran d'ouverture (le même
 *   que celui d'un film) qui ne se lève qu'en lecture ;
 * - `state` : `loading`, `playing`, `unavailable` ; `unavailableReason` :
 *   `youtube` (le défaut) ou `unsupported` ;
 * - `chromeShown` / `timelineShown` : estompé en lecture sans geste, tout
 *   disparaît ; la barre reste à l'opacité plancher — elle garde le focus.
 *   Pendant un défilement, l'habillage se voit, sans se focaliser ;
 * - `timeline` : la barre (absente tant que la durée n'est pas connue) ;
 *   `scrubTarget` : la cible d'un défilement ; `seekFlash` : un saut
 *   (« +30 s ») ;
 * - `tools` : les boutons à montrer — le câblage n'en donne que si le serveur
 *   déclare `trailers.player` ET qu'il y a de quoi choisir ;
 * - `panel` : le volet ouvert (une colonne de choix, `TrailerPanelSheet`) ;
 *   refermé, il s'efface d'un bloc (`handoff`), puis `onPanelExited` — le
 *   moment de rendre le focus au bouton qui l'avait ouvert ;
 * - `subtitle` : la réplique à l'écran (`SubtitleLayer` du grand lecteur).
 * Clés : `trailerTypes.ts`.
 */

export interface TrailerViewProps {
  state: "loading" | "playing" | "unavailable";
  /** Le titre de l'œuvre. */
  title: string;
  /** Au-dessus du titre : « Bande-annonce, VOSTFR » ; absent : « Bande-annonce ». */
  kicker?: string;
  /** L'image de l'œuvre : le fond du chargement et de l'indisponible. */
  backdropUri?: string;
  video?: ReactNode;
  /** L'habillage à l'écran (`trailerChromeShown(…).chrome`). */
  chromeShown?: boolean;
  /** La barre à l'écran (`trailerChromeShown(…).timeline`) — pendant un défilement aussi. */
  timelineShown?: boolean;
  /** La lecture lancée attend le réseau (le temps n'avance plus). */
  waiting?: boolean;
  /** Pourquoi rien ne se lit : YouTube qui refuse (défaut), ou une vidéo que le téléviseur ne sait pas lire. */
  unavailableReason?: "youtube" | "unsupported";
  timeline?: TrailerTimeline | null;
  paused?: boolean;
  scrubTarget?: number | null;
  seekFlash?: { label: string } | null;
  subtitle?: SubtitleCue | null;
  tools?: TrailerTools;
  panel?: TrailerPanelModel | null;
  onClose?: () => void;
  onPlayPause?: () => void;
  onOpenSubtitles?: () => void;
  onOpenQuality?: () => void;
  onPressTimeline?: () => void;
  onSelectSubtitle?: (key: string) => void;
  onSelectQuality?: (key: string) => void;
  onPanelExited?: () => void;
}

const NO_TOOLS: TrailerTools = { subtitles: false, quality: false };

/** Tout s'y lit sur le graphite du lecteur : la couleur du titre reste à sa fiche. */
export const TrailerView = memo(function TrailerView(props: TrailerViewProps) {
  return (
    <SkinProvider skin={PLAYER_SKIN}>
      <TrailerScreen {...props} />
    </SkinProvider>
  );
});

function TrailerScreen(props: TrailerViewProps) {
  const { state, title, backdropUri, video, chromeShown = true, waiting = false, unavailableReason = "youtube", panel, scrubTarget } = props;
  const { t } = useTranslation("common");
  const { t: tPlayer } = useTranslation("player");
  const kicker = props.kicker ?? t("trailer");
  const playing = state === "playing";
  // Le volet, gardé le temps de sa sortie : il s'efface d'un bloc, focus compris.
  const exit = useExit(!!panel, "handoff", props.onPanelExited);
  const lastPanel = useRef<TrailerPanelModel | null>(null);
  if (panel) lastPanel.current = panel;
  const shownPanel = exit.mounted ? lastPanel.current : null;
  const exitStyle = useAnimatedStyle(() => ({ opacity: Math.max(SWAP_FLOOR, exit.progress.value) }));
  // Sous un volet, l'habillage reste : c'est la page qu'il recouvre.
  const shown = playing && (chromeShown || (props.timelineShown ?? chromeShown) || !!panel);
  const labels: TrailerChromeLabels = {
    kicker,
    timeline: t("trailerTimeline"),
    play: tPlayer("play"),
    pause: tPlayer("pause"),
    subtitles: t("trailerSubtitles"),
    quality: t("trailerQuality"),
    leave: tPlayer("tv.openPage"),
  };

  return (
    <View style={styles.root}>
      <PageBody style={styles.film}>
        {state !== "unavailable" && video ? <View style={StyleSheet.absoluteFill}>{video}</View> : null}
        {playing && !video && backdropUri ? (
          <Image source={{ uri: backdropUri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} />
        ) : null}
        {playing && props.subtitle && !shownPanel ? <SubtitleLayer cue={props.subtitle} raised={shown} /> : null}

        {playing && props.timeline ? (
          <TrailerChrome
            title={title}
            labels={labels}
            timeline={props.timeline}
            tools={props.tools ?? NO_TOOLS}
            paused={props.paused === true}
            shown={shown}
            covered={!!panel}
            scrubTarget={scrubTarget}
            onPlayPause={props.onPlayPause}
            onOpenSubtitles={props.onOpenSubtitles}
            onOpenQuality={props.onOpenQuality}
            onLeave={props.onClose}
            onPressTimeline={props.onPressTimeline}
          />
        ) : null}
      </PageBody>
      {playing && waiting ? <BufferingBadge /> : null}

      {!playing ? (
        <OpeningScreen
          backdropUri={backdropUri}
          kicker={kicker}
          title={title}
          actions={<PillButton label={t("back")} focusKey={TRAILER_CLOSE_KEY} onPress={props.onClose} />}
        >
          {state === "loading"
            ? <OpeningWait text={tPlayer("prismPreparing")} />
            : <Text style={[OPENING_TEXT.say, styles.reason]}>{t(unavailableReason === "unsupported" ? "trailerUnavailableTv" : "trailerUnavailableYoutube")}</Text>}
        </OpeningScreen>
      ) : null}

      <Presented value={playing && props.seekFlash && scrubTarget == null ? props.seekFlash : null} motion="reveal">
        {(flash, appear) => <SeekFlash label={flash.label} appear={appear} />}
      </Presented>

      {shownPanel ? (
        <Animated.View style={[StyleSheet.absoluteFill, exitStyle]} pointerEvents="box-none">
          <TrailerPanelSheet
            panel={shownPanel}
            labels={{
              title: t(shownPanel.kind === "subtitles" ? "trailerSubtitles" : "trailerQuality"),
              auto: t("trailerQualityAuto"),
              note: t(shownPanel.kind === "subtitles" ? "trailerSubtitlesNote" : "trailerQualityNote"),
            }}
            onSelect={exit.leaving ? undefined : shownPanel.kind === "subtitles" ? props.onSelectSubtitle : props.onSelectQuality}
          />
        </Animated.View>
      ) : null}
    </View>
  );
}

const styles = StyleSheet.create({
  root: { flex: 1, backgroundColor: FILM_GROUND },
  film: { backgroundColor: "#000" },
  reason: { maxWidth: 1000 },
});
