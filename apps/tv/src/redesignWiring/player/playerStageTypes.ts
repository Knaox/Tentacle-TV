import type { PlaybackRefusal, QualityPreset } from "@tentacle-tv/shared";
import type { PlayerStageBaseProps } from "../../components/player/playerStageBaseProps";
import type { ScrubCountdownState } from "@tentacle-tv/tv-core";
import type { PrismStep } from "../../hooks/useTVPrismProgress";
import type { TVStillWatching } from "../../hooks/useTVStillWatching";

/**
 * Ce que l'écran du lecteur donne à l'habillage refondu : la base commune au
 * moteur (`PlayerStageBaseProps`), plus ce que la refonte montre.
 */
export interface PlayerRedesignStageProps extends Omit<PlayerStageBaseProps, "streamUrl" | "controls"> {
  /** Les contrôles, plus le décompte du défilement — l'écran passe déjà tout
   *  `useTVPlayerControls`. */
  controls: PlayerStageBaseProps["controls"] & { scrubCountdown: ScrubCountdownState | null };
  /** Null tant que le flux n'est pas résolu : l'écran de chargement couvre tout. */
  streamUrl: string | null;
  /** La résolution du flux a échoué : « Réessayer ». */
  failed: boolean;
  /** Les droits de lecture du compte refusent ce titre (docs/DROITS-UTILISATEURS.md § 9.2). */
  refusal?: PlaybackRefusal | null;
  /** Le jalon PrismCore en cours (tvOS), pendant la résolution. */
  prismStep: PrismStep | null;
  onRetry: () => void;
  /** Les durées RÉELLES des minuteurs de l'arbitre (saut, suite). */
  countdownTotals: { skipMs: number; nextMs: number };
  /** Les paliers de qualité proposés pour ce fichier. */
  qualityPresets: readonly QualityPreset[];
  /** L'utilisateur va noter l'épisode qu'il vient de voir : la suite ne part plus toute seule. */
  onRatingEngage: () => void;
  /** Ce que la pile de couches du Retour lit de l'orchestration (Apple TV). */
  back?: PlayerBackSource;
  /** « Vous regardez encore ? » — le contrôleur de l'écran (`useTVStillWatching`). */
  stillWatching?: TVStillWatching;
}

/** Le Retour du lecteur, côté orchestration (`useTVPlayerBack`, `useTVPlayerControls`). */
export interface PlayerBackSource {
  /** Un état passager prend le prochain Retour : défilement, carte « à
   *  suivre », passage automatique refusable, grâce après un Retour pris. */
  transient: boolean;
  /** Le routage partagé de ces états passagers. */
  routeBack: () => boolean;
  /** Masque l'habillage, la lecture continue. */
  hideOverlay: () => void;
}
