import { memo, useRef } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { TV_MOTION, TV_STAGE } from "@tentacle-tv/theme";
import { SoftGradient, STAGE_SIZE } from "../../background/SoftGradient";
import { FocusGroup } from "../../focus/FocusGroup";
import { Presented } from "../../motion/Presented";
import { useExit, useMotion } from "../../motion/useMotion";
import { SWAP_FLOOR } from "../../motion/useSwap";
import { scrim } from "../../theme/tokens";
import { EndScreen } from "./EndScreen";
import { EpisodesPanel } from "./EpisodesPanel";
import { FrameView } from "./FrameView";
import { OsdControls, type OsdControlsProps } from "./OsdControls";
import { OsdTimeline } from "./OsdTimeline";
import { OsdTopBar } from "./OsdTopBar";
import { BufferingBadge, ErrorBanner, QualityNotice } from "./PlaybackStatus";
import { PlaybackTrouble } from "./PlaybackTrouble";
import type { PlaybackTroubleModel, TroubleActionKey } from "./playbackTroubleTypes";
import { CONTROLS_TOP, TIMELINE_TOP } from "./playerLayout";
import { PlayerLoading } from "./PlayerLoading";
import type {
  EndScreenModel, FrameImage, PlayerLabels, PlayerMedia, PlayerPanel, PlayerPhase, PlayerTimeline, ScrubModel,
  SkipPillModel, StillWatchingModel, SubtitleCue, UpNextModel,
} from "./playerTypes";
import { ScrubOverlay } from "./ScrubOverlay";
import { SeekFlash } from "./SeekFlash";
import { SettingsPanel } from "./SettingsPanel";
import { SkipPill } from "./SkipPill";
import { StillWatchingCard } from "./StillWatchingCard";
import { SubtitleLayer } from "./SubtitleLayer";
import { TracksPanel } from "./TracksPanel";
import { UpNextCard } from "./UpNextCard";

/**
 * L'HABILLAGE du lecteur TV — tout ce qui se pose sur la vidéo, jamais la
 * vidéo elle-même (le moteur vit sous la vue, l'intégration le monte).
 *
 * Contrat : un état résolu en entrée, des gestes en sortie. Alimenté par :
 * - `usePlayerMediaState` : `paused`, `timeline` (displayTime, bufferedTime),
 *   `buffering` (isLoading && hasStarted), `error` (videoError, 8 s) ;
 * - `useTVPlayerControls` : `osdVisible` (overlayVisible, ou pause hors
 *   défilement), `scrub` (scrubbing, scrubPosition, speedLabel), `seekFlash`
 *   (skipFlash), et les gestes du transport ;
 * - `useTVTrickplay` : `scrub.frame`, `reloadFrame` (vignette de la position) ;
 * - `useTVPlaybackOverlay` (arbitre partagé) : `skip` (overlay skip ou
 *   nextButton, libellé par `skipPillLabel`), `upNext` (nextCard du
 *   générique), `endScreen` (nextCard final) — images et titres par
 *   `useNextEpisodeMedia` ;
 * - `useTVPrismProgress` : `phase.step` ; `useTVTrackLists` + qualité
 *   (`buildQualityLadder`, `extractSourceQuality`) : `panel` pistes et réglages ;
 *   `useSeasonBrowser` : `panel` épisodes ; `useTVSubtitleSync` : `subtitle` ;
 *   `useTVAutoQualityCap` : `notice`.
 * Les clés de focus sont listées dans chaque sous-vue ; aucune décision de
 * focus ici (entrée, Retour, restauration : l'intégration).
 *
 * Groupes (`FocusGroup`) : `player:osd` — tout l'habillage (Retour, frise,
 * commandes), là où l'intégration pose sa mémoire du dernier bouton ;
 * `player:timeline` — la frise, passive, que le focus TRAVERSE en montant des
 * commandes vers la pilule de saut.
 *
 * Mouvement (Apple TV) : l'habillage paraît vite — la frise et les commandes
 * montent de quelques points, la barre du haut descend — et s'efface
 * posément à l'inactivité (préréglage `chrome`) ; le badge de saut et la vue
 * du défilement entrent et sortent en fondu ; panneaux, carte « À suivre » et
 * écran de fin entrent en glissant (chacun chez lui). Un panneau REFERMÉ
 * s'efface d'un seul fondu, focus compris, pendant que l'habillage revient
 * dessous, sur place (préréglage `handoff`) : leur somme ne retombe jamais
 * sous le plein. Avant, le panneau disparaissait d'un coup et l'habillage
 * repartait de rien — la vidéo à nu une image ou deux, le clignotement de
 * Retour (filmé).
 */

export interface PlayerChromeViewProps extends Omit<OsdControlsProps, "transport" | "paused" | "labels"> {
  media: PlayerMedia;
  labels: PlayerLabels;
  phase: PlayerPhase;
  timeline: PlayerTimeline;
  transport: OsdControlsProps["transport"];
  paused: boolean;
  /** L'habillage à l'écran (commandes, frise, titre). */
  osdVisible: boolean;
  buffering?: boolean;
  scrub?: ScrubModel | null;
  seekFlash?: { forward: boolean; label: string } | null;
  skip?: SkipPillModel | null;
  upNext?: UpNextModel | null;
  endScreen?: EndScreenModel | null;
  panel?: PlayerPanel | null;
  /** Rechargement doux (piste, qualité) : l'image figée à la position. */
  reloadFrame?: FrameImage | null;
  /** Sous l'indicateur de chargement : pourquoi l'attente (un transcodage lent). */
  bufferingHint?: string | null;
  /** « Qualité réduite… » — le plafond automatique de débit. */
  notice?: string | null;
  error?: { title: string; message?: string } | null;
  subtitle?: SubtitleCue | null;
  onBack?: () => void;
  onRetry?: () => void;
  onSkip?: () => void;
  onDismissSkip?: () => void;
  onPlayNext?: () => void;
  onDismissNext?: () => void;
  /** L'affiche de fin refusée : retour à la fiche. */
  onLeaveEnd?: () => void;
  onSelectSeason?: (id: string) => void;
  onSelectEpisode?: (id: string) => void;
  onSelectAudio?: (key: string) => void;
  onSelectSubtitle?: (key: string) => void;
  onSelectQuality?: (key: string) => void;
  onClosePanel?: () => void;
  /** Le panneau refermé a fini de s'effacer (il gardait le focus pendant son
   *  fondu) : l'intégration rend le focus au bouton qui l'avait ouvert. */
  onPanelExited?: () => void;
  /** Le message-outil quand un serveur ne répond plus (`PlaybackTrouble`). */
  trouble?: PlaybackTroubleModel | null;
  /** Son panneau, activé, tient le focus : l'habillage recule devant lui. */
  troubleCovers?: boolean;
  onTroubleAction?: (key: TroubleActionKey) => void;
  /** « Vous regardez encore ? » — l'encart du coin, par-dessus le reste ; il tait l'habillage. */
  stillWatching?: StillWatchingModel | null;
  onStillWatchingContinue?: () => void;
  onStillWatchingPause?: () => void;
  onStillWatchingResume?: () => void;
}

const SAFE = TV_STAGE.safe;
/** Le voile du bas, sous la frise et les commandes. */
const BOTTOM_SCRIM = 540;

export const PlayerChromeView = memo(function PlayerChromeView(props: PlayerChromeViewProps) {
  const { media, labels, phase, timeline, paused, osdVisible, scrub, panel, endScreen, upNext, skip } = props;
  const playing = phase.kind === "playing";
  // L'habillage recule devant ce qui le recouvre : panneau, défilement, fin,
  // message-outil activé.
  const covers = !!props.troubleCovers;
  const chrome = playing && osdVisible && !panel && !scrub && !endScreen && !covers;
  // « Vous regardez encore ? » prend le coin bas-droit : la pilule et la carte « À suivre » s'effacent.
  const cornerTaken = !!props.stillWatching;
  const trouble = playing ? props.trouble ?? null : null;
  const troublePanel = trouble?.mode === "panel";
  // Le panneau, gardé le temps de sa sortie : il s'efface d'un bloc, focus
  // compris, pendant que l'habillage revient — le même relais (`handoff`)
  // pour les deux ; aucun geste n'y agit plus.
  const exit = useExit(!!panel, "handoff", props.onPanelExited);
  const live = !exit.leaving;
  const lastPanel = useRef<PlayerPanel | null>(null);
  if (panel) lastPanel.current = panel;
  const shownPanel = exit.mounted ? lastPanel.current : null;
  const shown = useMotion(chrome, shownPanel !== null ? "handoff" : "chrome");
  const shownTop = useMotion(chrome, shownPanel !== null ? "handoffTop" : "chrome");
  // Sous un panneau, l'habillage s'éteint et se rallume SUR PLACE : il ne
  // monte ni ne descend — seule l'inactivité le fait partir en glissant.
  const lift = useMotion(chrome || shownPanel !== null, "chrome");
  const dim = useMotion(playing && paused && !scrub && !endScreen, "veil");
  const chromeStyle = useAnimatedStyle(() => ({ opacity: shown.value }));
  // Le haut a sa propre courbe sous un panneau (`handoffTop`) : sa part de
  // l'opacité de l'ensemble, jamais plus.
  const topStyle = useAnimatedStyle(() => ({
    opacity: shown.value > 0.001 ? Math.min(1, shownTop.value / shown.value) : 1,
    transform: [{ translateY: -TV_MOTION.player.chromeDrop * (1 - lift.value) }],
  }));
  const bottomStyle = useAnimatedStyle(() => ({ transform: [{ translateY: TV_MOTION.player.chromeRise * (1 - lift.value) }] }));
  // Jamais tout à fait 0 : tvOS tiendrait pour caché le focus qu'il garde, et
  // le chercherait ailleurs avant que l'intégration ne le rende (`SWAP_FLOOR`).
  const exitStyle = useAnimatedStyle(() => ({ opacity: Math.max(SWAP_FLOOR, exit.progress.value) }));
  const dimStyle = useAnimatedStyle(() => ({ opacity: dim.value }));
  return (
    <View style={StyleSheet.absoluteFill} pointerEvents="box-none">
      {props.reloadFrame ? (
        <View style={StyleSheet.absoluteFill} pointerEvents="none">
          <FrameView frame={props.reloadFrame} />
        </View>
      ) : null}
      <Animated.View pointerEvents="none" style={[StyleSheet.absoluteFill, styles.pauseDim, dimStyle]} />
      {props.subtitle && playing && !scrub && !endScreen ? <SubtitleLayer cue={props.subtitle} raised={chrome} /> : null}
      <Animated.View style={[StyleSheet.absoluteFill, chromeStyle]} pointerEvents={chrome ? "box-none" : "none"}>
        <FocusGroup focusKey="player:osd" style={StyleSheet.absoluteFill} pointerEvents="box-none">
          <SoftGradient width={STAGE_SIZE.width} height={BOTTOM_SCRIM} colors={[scrim(0), scrim(0.66), scrim(0.94)]} locations={[0, 0.48, 1]} style={styles.bottomScrim} />
          <Animated.View style={[StyleSheet.absoluteFill, topStyle]} pointerEvents="box-none">
            <OsdTopBar media={media} onBack={props.onBack} />
          </Animated.View>
          <Animated.View style={[StyleSheet.absoluteFill, bottomStyle]} pointerEvents="box-none">
            <FocusGroup focusKey="player:timeline" style={styles.timeline} pointerEvents="none">
              <OsdTimeline position={timeline.position} duration={timeline.duration} buffered={timeline.buffered} segments={timeline.segments} />
            </FocusGroup>
            <View style={styles.controls} pointerEvents="box-none">
              <OsdControls
                transport={props.transport}
                paused={paused}
                labels={labels}
                onPlayPause={props.onPlayPause}
                onSeekBack={props.onSeekBack}
                onSeekForward={props.onSeekForward}
                onScrub={props.onScrub}
                onPrevious={props.onPrevious}
                onNext={props.onNext}
                onOpenEpisodes={props.onOpenEpisodes}
                onOpenTracks={props.onOpenTracks}
                onOpenSettings={props.onOpenSettings}
              />
            </View>
          </Animated.View>
        </FocusGroup>
      </Animated.View>
      {(props.buffering || props.reloadFrame) && !troublePanel ? <BufferingBadge hint={props.bufferingHint} /> : null}
      <PlaybackTrouble model={trouble} onAction={props.onTroubleAction} />
      <Presented value={props.seekFlash && !scrub ? props.seekFlash : null} motion="reveal">
        {(flash, appear) => <SeekFlash forward={flash.forward} label={flash.label} appear={appear} />}
      </Presented>
      {props.notice && playing && !trouble ? <QualityNotice text={props.notice} /> : null}
      {props.error && !troublePanel ? <ErrorBanner title={props.error.title} message={props.error.message} /> : null}
      {skip && playing && !scrub && !panel && !endScreen && !covers && !cornerTaken ? (
        <SkipPill model={skip} raised={chrome} dismissLabel={labels.dismiss} onSkip={props.onSkip} onDismiss={props.onDismissSkip} />
      ) : null}
      {upNext && playing && !scrub && !panel && !endScreen && !covers && !cornerTaken ? (
        <UpNextCard model={upNext} labels={labels} onPlayNext={props.onPlayNext} onDismiss={props.onDismissNext} />
      ) : null}
      <Presented value={scrub && playing ? scrub : null} motion="reveal">
        {(value, appear) => (
          <ScrubOverlay scrub={value} timeline={timeline} confirmLabel={labels.scrubConfirm} cancelLabel={labels.scrubCancel} appear={appear} />
        )}
      </Presented>
      {shownPanel ? (
        <Animated.View style={[StyleSheet.absoluteFill, exitStyle]} pointerEvents="box-none">
          {shownPanel.kind === "episodes" ? (
            <EpisodesPanel
              model={shownPanel.episodes}
              labels={labels}
              onSelectSeason={live ? props.onSelectSeason : undefined}
              onSelectEpisode={live ? props.onSelectEpisode : undefined}
              onClose={live ? props.onClosePanel : undefined}
            />
          ) : null}
          {shownPanel.kind === "tracks" ? (
            <TracksPanel
              model={shownPanel.tracks}
              labels={labels}
              onSelectAudio={live ? props.onSelectAudio : undefined}
              onSelectSubtitle={live ? props.onSelectSubtitle : undefined}
              onClose={live ? props.onClosePanel : undefined}
            />
          ) : null}
          {shownPanel.kind === "settings" ? (
            <SettingsPanel
              model={shownPanel.settings}
              labels={labels}
              onSelectQuality={live ? props.onSelectQuality : undefined}
              onClose={live ? props.onClosePanel : undefined}
            />
          ) : null}
        </Animated.View>
      ) : null}
      {endScreen ? <EndScreen model={endScreen} labels={labels} onPlayNext={props.onPlayNext} onLeave={props.onLeaveEnd} /> : null}
      {props.stillWatching && playing ? (
        <StillWatchingCard
          model={props.stillWatching}
          onContinue={props.onStillWatchingContinue}
          onPause={props.onStillWatchingPause}
          onResume={props.onStillWatchingResume}
        />
      ) : null}
      {phase.kind !== "playing" ? <PlayerLoading media={media} phase={phase} labels={labels} onBack={props.onBack} onRetry={props.onRetry} /> : null}
    </View>
  );
});

const styles = StyleSheet.create({
  pauseDim: { backgroundColor: scrim(0.28) },
  bottomScrim: { top: STAGE_SIZE.height - BOTTOM_SCRIM },
  timeline: { position: "absolute", left: SAFE.x, right: SAFE.x, top: TIMELINE_TOP },
  controls: { position: "absolute", left: SAFE.x, right: SAFE.x, top: CONTROLS_TOP - 24 },
});
