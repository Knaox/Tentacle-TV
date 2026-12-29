import type { PlaybackOverlayView } from "@tentacle-tv/core/generated/PlaybackOverlayView";
import type { PlaybackWatchItem } from "@tentacle-tv/core/generated/PlaybackWatchItem";
import type { PlayerLoad } from "@tentacle-tv/core/generated/PlayerLoad";
import type { PlayerMotion } from "@tentacle-tv/core/generated/PlayerMotion";
import type { PlayerPresence } from "@tentacle-tv/core/generated/PlayerPresence";
import type { PlayerSessionState } from "@tentacle-tv/core/generated/PlayerSessionState";

/** Ce que l'écran sait d'une séance, à cet instant. Tout vient du moteur, sauf ce que fait un lecteur mené par l'app. */
export interface SessionView {
  /** De la demande à la première image : l'attente se montre. */
  opening: boolean;
  /** Le moteur n'est pas là, ou refuse d'ouvrir. */
  dead: boolean;
  item: PlaybackWatchItem | null;
  state: PlayerSessionState | null;
  load: PlayerLoad | null;
  /** Le lecteur de cette ouverture est tenu en NATIF : le numéro de la séance, avec lequel il se présente au moteur ; sinon `null`. */
  native: number | null;
  overlay: PlaybackOverlayView | null;
  presence: PlayerPresence;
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
  opening: false, dead: false, item: null, state: null, load: null, native: null, overlay: null,
  presence: { kind: "quiet" }, paused: false, rate: 1, started: false, ready: false, buffering: true, ended: false, closing: false,
};

/** Ce qui se voit d'un lecteur, en dehors de sa position. */
export type PlayerEdges = Pick<PlayerMotion, "started" | "paused" | "buffering" | "ended">;

/** Ce que ces bords changent à l'écran ; `null` : rien. Une image de ce titre a paru : l'attente d'ouverture ne revient plus. */
export function afterEdges(view: SessionView, { started: ready, paused, buffering, ended }: PlayerEdges): Partial<SessionView> | null {
  const started = view.started || ready;
  const same = started === view.started && ready === view.ready && paused === view.paused && buffering === view.buffering && ended === view.ended;
  return same ? null : { started, ready, paused, buffering, ended, opening: view.opening && !started };
}
