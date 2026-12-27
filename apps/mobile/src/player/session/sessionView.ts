import type { PlaybackOverlayView } from "@tentacle-tv/core/generated/PlaybackOverlayView";
import type { PlaybackWatchItem } from "@tentacle-tv/core/generated/PlaybackWatchItem";
import type { PlayerLoad } from "@tentacle-tv/core/generated/PlayerLoad";
import type { PlayerPresence } from "@tentacle-tv/core/generated/PlayerPresence";
import type { PlayerSessionState } from "@tentacle-tv/core/generated/PlayerSessionState";
import type { QualityDropNoticeView } from "@tentacle-tv/core/generated/QualityDropNoticeView";

/** Ce que l'écran sait d'une séance, à cet instant. Tout vient du moteur, sauf la pause et la vitesse, que le lecteur tient. */
export interface SessionView {
  /** De la demande à la première image : l'attente se montre. */
  opening: boolean;
  /** Le moteur n'est pas là, ou refuse d'ouvrir. */
  dead: boolean;
  item: PlaybackWatchItem | null;
  state: PlayerSessionState | null;
  load: PlayerLoad | null;
  overlay: PlaybackOverlayView | null;
  presence: PlayerPresence;
  /** « Qualité réduite », tant qu'on ne l'a pas chassée. */
  notice: { notice: QualityDropNoticeView; forgettable: boolean } | null;
  paused: boolean;
  rate: number;
  /** Une image de ce titre a paru : l'attente d'ouverture est finie, même si son flux se refait ensuite. */
  started: boolean;
  /** L'ouverture en cours a montré son image : faux chaque fois que le flux se refait. */
  ready: boolean;
  /** Le lecteur attend des données. */
  buffering: boolean;
  /** Le film est arrivé au bout. */
  ended: boolean;
  /** On quitte : la séance est fermée, ce qui se voit ne bouge plus jusqu'à ce que la page soit partie. */
  closing: boolean;
}

export const CLOSED: SessionView = {
  opening: false, dead: false, item: null, state: null, load: null, overlay: null,
  presence: { kind: "quiet" }, notice: null, paused: false, rate: 1, started: false, ready: false, buffering: true, ended: false, closing: false,
};
