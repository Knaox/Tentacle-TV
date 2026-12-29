/**
 * LA MUSIQUE DE L'APP, vue de l'écran. Le moteur la tient (file, titre, source, reprise, ce qui la met en pause et ce qui
 * l'arrête) et mène le son en natif, JavaScript endormi ou non. Ici : sa vue courte, relue quand il dit qu'elle a changé, et
 * les gestes, passés tels quels. Aucune règle, et rien ne tourne au repos ni app derrière.
 */
import { AppState } from "react-native";
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { announceUnavailableTrack } from "@tentacle-tv/shared/octave";
import type { OctaveListeningView } from "@tentacle-tv/core/generated/octave/OctaveListeningView";
import type { OctaveMusicMoment } from "@tentacle-tv/core/generated/octave/OctaveMusicMoment";
import type { OctavePlayerAction } from "@tentacle-tv/core/generated/octave/OctavePlayerAction";
import type { QueueGesture } from "@tentacle-tv/core/generated/octave/QueueGesture";
import { whenOfflineReady } from "@/offline/engineRuntime";
import { whenCoreLaunched } from "../../core/coreLaunch";
import { attachOctaveAudio, isOctaveAudioAvailable, onOctavePosition } from "../../../modules/octave-audio";

/** La vue du moteur ; le titre en cours est celui des listes, tel quel. */
export type MusicView = Omit<OctaveListeningView, "snapshot"> & {
  snapshot: Omit<OctaveListeningView["snapshot"], "current"> & { current: MusicTrack | null };
};

export interface MusicPosition {
  positionMs: number;
  durationMs: number | null;
  /** Le son avance : la barre glisse entre deux nouvelles. */
  running: boolean;
  /** Quand elle a été dite (`Date.now()`). */
  at: number;
}

const SILENCE: MusicView = {
  snapshot: { current: null, wantsPlay: false, phase: "idle", durationMs: null, volume: 1, muted: false, format: null, origin: null, fromDevice: false, error: null, notice: null },
  position: { positionMs: 0, durationMs: null, running: false },
  artist: "", artwork: null, notice: null, hasNext: false, shuffle: false, repeat: "off", contextId: null, launch: 0, from: null, albumPath: null, artistPath: null, nextArtwork: null, previousArtwork: null,
};

/** Une valeur, et qui la regarde. */
function store<T>(first: T) {
  let value = first;
  const watchers = new Set<() => void>();
  return {
    get: (): T => value,
    set: (next: T): void => {
      value = next;
      watchers.forEach((tell) => tell());
    },
    subscribe: (tell: () => void): (() => void) => {
      watchers.add(tell);
      return () => { watchers.delete(tell); };
    },
  };
}

const view = store<MusicView>(SILENCE);
const position = store<MusicPosition>({ ...SILENCE.position, at: 0 });

export const musicView = { get: view.get, subscribe: view.subscribe };
export const musicPosition = { get: position.get, subscribe: position.subscribe };

/** Pas de module audio dans ce binaire : aucun bouton de lecture ne fait rien, et rien ne tombe. */
export const canPlayMusic = isOctaveAudioAvailable;

let opened: Promise<boolean> | null = null;

/**
 * Relie le son, le moteur et cet écran : au premier usage d'Octave, une fois par chargement du JavaScript. La musique qui
 * jouait déjà (JavaScript rechargé) se retrouve telle quelle. Une ouverture ratée ne se garde pas : le geste suivant la retente.
 */
export function openMusic(): Promise<boolean> {
  opened ??= open().catch(() => false).then((ok) => {
    if (!ok) opened = null;
    return ok;
  });
  return opened;
}

async function open(): Promise<boolean> {
  // Un titre partagé vers l'app FERMÉE monte Octave avant que le moteur soit lancé : la porte dirait « il n'y a pas de moteur ».
  await whenCoreLaunched();
  const door = await whenCoreDoorSettled();
  // La base du hors ligne d'abord : le moteur y prend lui-même les titres gardés, dès qu'il sait que la musique est là.
  await whenOfflineReady();
  if (!door || !(await attachOctaveAudio())) return false;
  door.subscribe((event) => {
    if (event.domain === "octave" && (event.type === "playerChanged" || event.type === "queueChanged")) void refresh();
    // Un geste a visé un titre indisponible : l'avis d'Octave le dit.
    if (event.domain === "octave" && event.type === "trackUnavailable") announceUnavailableTrack(event.track as unknown as MusicTrack | null);
    // De retour sur un compte, sa musique est là avant la séance qui ouvre ses pochettes : la vue se relit avec elle.
    if (event.domain === "session" && event.type === "changed" && event.session) void refresh();
  });
  AppState.addEventListener("change", (state) => { if (state === "active" && late) void refresh(); });
  onOctavePosition((told) => {
    // Un titre qui s'ouvre : la position est encore celle du précédent, celle du moteur fait foi.
    if (view.get().snapshot.phase !== "starting") position.set({ ...told, at: Date.now() });
  });
  await refresh();
  return true;
}

let asking = false;
/** Quelque chose a changé depuis la dernière lecture de la vue. */
let late = false;

/** Relit la vue ; plusieurs changements d'un coup n'en font qu'une. App derrière, elle attend le retour. */
async function refresh(): Promise<void> {
  late = true;
  if (asking || AppState.currentState === "background") return;
  asking = true;
  try {
    const door = await whenCoreDoorSettled();
    while (door && late) {
      late = false;
      const answer = await askCore(door, { domain: "octave", type: "listeningView" });
      if (answer.ok) show(answer.data as unknown as MusicView);
    }
  } finally {
    asking = false;
  }
}

function show(next: MusicView): void {
  const before = view.get().snapshot.current?.key;
  view.set(next);
  // Le son dit sa position lui-même pendant l'écoute : celle de la vue ne sert qu'au départ, et à l'arrêt.
  if (!next.position.running || next.snapshot.current?.key !== before) position.set({ ...next.position, at: Date.now() });
}

async function tell(action: OctavePlayerAction): Promise<void> {
  if (!(await openMusic())) return;
  const door = await whenCoreDoorSettled();
  if (!door) return;
  const answer = await askCore(door, { domain: "octave", type: "player", ...action });
  // Un saut ne change ni le titre ni la file : la réponse porte la position.
  if (answer.ok && action.do === "seek") position.set({ ...answer.data.position, at: Date.now() });
}

const queue = (gesture: QueueGesture): void => void tell({ do: "queue", gesture });
const sent = (tracks: readonly MusicTrack[]) => tracks as unknown as Record<string, unknown>[];

/** Les gestes de la musique. */
export const music = {
  playList: (tracks: readonly MusicTrack[], index: number, contextId: string | null): void => void tell({ do: "playList", tracks: sent(tracks), index, contextId }),
  playShuffled: (tracks: readonly MusicTrack[], contextId: string): void => void tell({ do: "playShuffled", tracks: sent(tracks), contextId }),
  /** Un titre de la rubrique « Suggestions pour la suite » d'une playlist. */
  playSuggestion: (playlistId: string, key: string, tracks: readonly MusicTrack[]): void => void tell({ do: "playSuggestion", playlistId, key, tracks: sent(tracks) }),
  toggle: (): void => void tell({ do: "toggle" }),
  next: (): void => void tell({ do: "next" }),
  previous: (): void => void tell({ do: "previous" }),
  seek: (positionMs: number): void => void tell({ do: "seek", positionMs }),
  /** « Arrêter la musique » : la lecture s'arrête, la file se vide. */
  stop: (): void => void tell({ do: "clear" }),
  playNext: (tracks: readonly MusicTrack[]): void => queue({ type: "playNext", tracks: sent(tracks) }),
  enqueue: (tracks: readonly MusicTrack[]): void => queue({ type: "enqueue", tracks: sent(tracks) }),
  setShuffle: (on: boolean): void => queue({ type: "setShuffle", on }),
  cycleRepeat: (): void => queue({ type: "cycleRepeat" }),
  jumpTo: (uid: string): void => queue({ type: "jumpTo", uid }),
  remove: (uid: string): void => queue({ type: "remove", uid }),
  move: (uid: string, toIndex: number): void => queue({ type: "move", uid, toIndex }),
  clearQueue: (): void => queue({ type: "clearUserQueue" }),
  markFavorite: (key: string, favorite: boolean): void => queue({ type: "patchTracks", key, patch: { favorite } }),
};

/** « Reprendre » d'un widget : l'écoute en pause repart, sinon la dernière de ce compte revient. Faux : plus rien à reprendre. */
export async function resumeLast(): Promise<boolean> {
  if (!(await openMusic())) return false;
  const door = await whenCoreDoorSettled();
  const answer = door && (await askCore(door, { domain: "octave", type: "resumeLast" }));
  return !!answer && answer.ok && answer.data;
}

/** Quelque chose arrive dans l'app : la musique fait ce que dit la règle du moteur. Jamais ouverte : rien à dire. */
export async function tellMusic(moment: OctaveMusicMoment): Promise<void> {
  if (!opened) return;
  const door = await whenCoreDoorSettled();
  if (door) await askCore(door, { domain: "octave", type: "musicMoment", moment });
}
