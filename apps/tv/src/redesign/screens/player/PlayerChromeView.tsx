import { memo, useRef } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { SoftGradient, STAGE_SIZE } from "../../background/SoftGradient";
import { PageBody } from "../../motion/PageBody";
import { Presented } from "../../motion/Presented";
import { useExit, useMotion } from "../../motion/useMotion";
import { SWAP_FLOOR } from "../../motion/useSwap";
import { SkinProvider } from "../../skin/SkinProvider";
import { EndScreen } from "./EndScreen";
import { FrameView } from "./FrameView";
import { LiveOsd } from "./LiveOsd";
import type { OsdControlsProps } from "./OsdControls";
import { OsdStill } from "./OsdStill";
import { BufferingBadge, ErrorBanner, QualityNotice } from "./PlaybackStatus";
import { PlaybackTrouble } from "./PlaybackTrouble";
import type { PlaybackTroubleModel, TroubleActionKey } from "./playbackTroubleTypes";
import { CORNER_BUTTON, CORNER_GAP, CORNER_RAISE } from "./playerLayout";
import { PlayerLoading } from "./PlayerLoading";
import { PlayerPanels, type PlayerPanelActions } from "./PlayerPanels";
import type {
  EndScreenModel, FrameImage, PlayerLabels, PlayerMedia, PlayerPanel, PlayerPhase, PlayerTimeline, ScrubModel,
  SkipPillModel, StillWatchingModel, SubtitleCue, UpNextModel,
} from "./playerTypes";
import { ScrubOverlay } from "./ScrubOverlay";
import { SeekFlash } from "./SeekFlash";
import { SkipPill } from "./SkipPill";
import { StillWatchingCard } from "./StillWatchingCard";
import { SubtitleLayer } from "./SubtitleLayer";
import { BOTTOM_SHADE, PLAYER_SKIN } from "./surfaces";
import { UpNextCard } from "./UpNextCard";

/**
 * L'HABILLAGE du lecteur TV — tout ce qui se pose sur la vidéo, jamais la
 * vidéo elle-même (le moteur vit sous la vue, l'intégration le monte).
 *
 * Contrat : un état résolu en entrée, des gestes en sortie (l'intégration :
 * `redesignWiring/player/usePlayerChrome`). Les clés de focus sont listées
 * dans chaque sous-vue ; aucune décision de focus ici (entrée, Retour,
 * restauration : l'intégration).
 *
 * L'image d'abord : du graphite (`PLAYER_SKIN`), un seul voile au pied, et de
 * bas en haut une rangée de commandes, les durées, la barre, le titre
 * (`playerLayout`). Rien d'autre. Tout ce que le lecteur PROPOSE tient dans le
 * même coin (`Corner`).
 *
 * DEUX dessins de l'habillage, au même endroit. Le vrai (`LiveOsd`) tient la
 * télécommande ; il se cache dès qu'autre chose la prend, et tvOS ne le voit
 * plus. Sa copie inerte (`OsdStill`) se montre alors à sa place : sous un
 * volet, et pendant l'avance, où la barre suit la cible. Le passage de l'un à
 * l'autre ne se voit pas : la copie est posée d'un coup, dessous.
 *
 * Mouvement (Apple TV) : l'habillage monte, un morceau après l'autre
 * (`playerMotion`) ; un volet glisse depuis la droite et l'image recule derrière
 * lui (`PageBody`), puis il s'efface d'un seul fondu, focus compris, quand il se
 * referme (`handoff`).
 */

export interface PlayerChromeViewProps extends Omit<OsdControlsProps, "inert">, PlayerPanelActions {
  media: PlayerMedia;
  labels: PlayerLabels;
  phase: PlayerPhase;
  timeline: PlayerTimeline;
  /** L'habillage à l'écran (commandes, barre, titre). */
  osdVisible: boolean;
  /** OK sur la barre : l'avance s'ouvre, sans bouger. */
  onScrub?: () => void;
  buffering?: boolean;
  scrub?: ScrubModel | null;
  seekFlash?: { label: string } | null;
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
  /** « Retour », sur l'écran d'ouverture. */
  onBack?: () => void;
  onRetry?: () => void;
  onSkip?: () => void;
  onDismissSkip?: () => void;
  onPlayNext?: () => void;
  onDismissNext?: () => void;
  /** La fin d'un épisode refusée : retour à la fiche. */
  onLeaveEnd?: () => void;
  /** Noter l'épisode qu'on vient de voir. */
  onRateEpisode?: () => void;
  /** Le volet refermé a fini de s'effacer (il gardait le focus pendant son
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

/** La hauteur d'un encart du coin (« À suivre ») sous un autre : trois lignes de titre au plus. */
const CORNER_BOX = 400;

/** Ce que le message-outil monte : l'habillage est là, ou une proposition tient déjà le coin. */
function troubleLift(chrome: boolean, pill: boolean, card: boolean): number {
  return (chrome ? CORNER_RAISE : 0) + (card ? CORNER_BOX + CORNER_GAP : pill ? CORNER_BUTTON + CORNER_GAP : 0);
}

/** Le graphite pour tout ce qui suit, briques partagées comprises : le film ne se teinte pas. */
export const PlayerChromeView = memo(function PlayerChromeView(props: PlayerChromeViewProps) {
  return (
    <SkinProvider skin={PLAYER_SKIN}>
      <Chrome {...props} />
    </SkinProvider>
  );
});

/** Le seul voile, au pied : sous l'habillage, sa copie et l'avance — il ne bouge pas de l'un à l'autre. */
const Shade = memo(function Shade({ shown }: { shown: boolean }) {
  const p = useMotion(shown, "chrome");
  const fade = useAnimatedStyle(() => ({ opacity: p.value }));
  return (
    <Animated.View needsOffscreenAlphaCompositing={false} pointerEvents="none" style={[styles.shade, fade]}>
      <SoftGradient width={STAGE_SIZE.width} height={BOTTOM_SHADE.height} colors={BOTTOM_SHADE.colors} locations={BOTTOM_SHADE.locations} />
    </Animated.View>
  );
});

function Chrome(props: PlayerChromeViewProps) {
  const { media, labels, phase, timeline, transport, paused, osdVisible, panel, endScreen, upNext, skip } = props;
  const playing = phase.kind === "playing";
  const scrub = playing ? props.scrub ?? null : null;
  // L'habillage recule devant ce qui le recouvre : volet, avance, fin,
  // message-outil activé.
  const covers = !!props.troubleCovers;
  const chrome = playing && osdVisible && !panel && !scrub && !endScreen && !covers;
  // « Vous regardez encore ? » prend le coin bas-droit : la pilule et la carte « À suivre » s'effacent.
  const cornerTaken = !!props.stillWatching;
  const trouble = playing ? props.trouble ?? null : null;
  const troublePanel = trouble?.mode === "panel";
  // Le volet, gardé le temps de sa sortie : il s'efface d'un bloc, focus
  // compris, pendant que l'habillage revient ; aucun geste n'y agit plus.
  const exit = useExit(!!panel, "handoff", props.onPanelExited);
  const lastPanel = useRef<PlayerPanel | null>(null);
  if (panel) lastPanel.current = panel;
  const shownPanel = exit.mounted ? lastPanel.current : null;
  // Jamais tout à fait 0 : tvOS tiendrait pour caché le focus qu'il garde, et
  // le chercherait ailleurs avant que l'intégration ne le rende (`SWAP_FLOOR`).
  const exitStyle = useAnimatedStyle(() => ({ opacity: Math.max(SWAP_FLOOR, exit.progress.value) }));
  const free = playing && !scrub && !panel && !endScreen && !covers && !cornerTaken;
  const pill = free ? skip : null;
  const card = free ? upNext : null;
  const osd = { media, timeline, transport, paused, labels };
  // Une copie de l'habillage est à l'écran : le vrai s'efface et revient sur place, par-dessus elle.
  const still = shownPanel !== null && !endScreen;
  // Le vrai habillage vient de l'avance, ou y va : la même grille, sans qu'il monte ni descende.
  const wasScrubbing = useRef(false);
  const relayed = still || !!scrub || wasScrubbing.current;
  wasScrubbing.current = !!scrub;
  return (
    <View style={StyleSheet.absoluteFill} pointerEvents="box-none">
      {/* Le corps de la page : sous un volet, il recule avec la vidéo (`PlayerRedesignStage`). */}
      <PageBody>
        {props.reloadFrame ? (
          <View style={StyleSheet.absoluteFill} pointerEvents="none">
            <FrameView frame={props.reloadFrame} />
          </View>
        ) : null}
        {props.subtitle && playing && !scrub && !endScreen ? <SubtitleLayer cue={props.subtitle} raised={chrome || still} /> : null}
        <Shade shown={chrome || still || !!scrub} />
        {still ? <OsdStill {...osd} /> : null}
        <Presented value={scrub} motion="reveal">
          {(value, appear) => <ScrubOverlay {...osd} scrub={value} appear={appear} />}
        </Presented>
        <LiveOsd
          {...osd}
          shown={chrome}
          relayed={relayed}
          onScrub={props.onScrub}
          onPlayPause={props.onPlayPause}
          onSeekBack={props.onSeekBack}
          onSeekForward={props.onSeekForward}
          onPrevious={props.onPrevious}
          onNext={props.onNext}
          onOpenEpisodes={props.onOpenEpisodes}
          onOpenTracks={props.onOpenTracks}
          onOpenSettings={props.onOpenSettings}
        />
      </PageBody>
      {(props.buffering || props.reloadFrame) && !troublePanel ? <BufferingBadge hint={props.bufferingHint} /> : null}
      <PlaybackTrouble model={trouble} lift={troubleLift(chrome, !!pill, !!card || cornerTaken)} onAction={props.onTroubleAction} />
      <Presented value={props.seekFlash && !scrub ? props.seekFlash : null} motion="reveal">
        {(flash, appear) => <SeekFlash label={flash.label} appear={appear} />}
      </Presented>
      {props.notice && playing && !trouble ? <QualityNotice text={props.notice} /> : null}
      {props.error && !troublePanel ? <ErrorBanner title={props.error.title} message={props.error.message} /> : null}
      {pill ? (
        <SkipPill model={pill} raised={chrome} dismissLabel={labels.dismiss} onSkip={props.onSkip} onDismiss={props.onDismissSkip} />
      ) : null}
      {card ? <UpNextCard model={card} labels={labels} onPlayNext={props.onPlayNext} onDismiss={props.onDismissNext} /> : null}
      {shownPanel ? (
        <Animated.View style={[StyleSheet.absoluteFill, exitStyle]} pointerEvents="box-none">
          <PlayerPanels
            panel={shownPanel}
            labels={labels}
            live={!exit.leaving}
            onSelectSeason={props.onSelectSeason}
            onSelectEpisode={props.onSelectEpisode}
            onSelectAudio={props.onSelectAudio}
            onSelectSubtitle={props.onSelectSubtitle}
            onSelectQuality={props.onSelectQuality}
          />
        </Animated.View>
      ) : null}
      {endScreen ? (
        <PageBody>
          <EndScreen model={endScreen} labels={labels} onPlayNext={props.onPlayNext} onLeave={props.onLeaveEnd} onRate={props.onRateEpisode} />
        </PageBody>
      ) : null}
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
}

const styles = StyleSheet.create({
  shade: { position: "absolute", left: 0, top: STAGE_SIZE.height - BOTTOM_SHADE.height, width: STAGE_SIZE.width, height: BOTTOM_SHADE.height },
});
