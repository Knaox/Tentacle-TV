/**
 * CE QUE LA PAGE DONNE AUX WIDGETS d'Octave. Le titre et l'état viennent du son, en natif (`modules/octave-audio`) ; ici : la dernière
 * écoute, pour la reprendre app fermée, et tout effacer quand le compte change ou s'en va.
 */
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { SessionView } from "@tentacle-tv/core/generated/SessionView";
import { octaveWidget } from "../../../modules/octave-audio";
import { octaveStorage, subscribeOctaveMode } from "../mode/octaveModeStore";
import { music, musicView, openMusic } from "../player/music";
import { KEPT_TRACKS, WIDGET_KEY, atTrack, claimWidget, keepListening, listeningOwner, readListening, type TextStorage } from "./lastListening";

let owner: string | null = null;

/** Le stockage n'est branché qu'une fois relu, un peu après le montage de l'app. */
const storageReady = (): Promise<TextStorage> => new Promise((done) => {
  const now = octaveStorage();
  if (now) return done(now);
  const stop = subscribeOctaveMode(() => {
    const late = octaveStorage();
    if (late) { stop(); done(late); }
  });
});

/**
 * Le compte de cette app change, ou s'en va : rien de l'ancien ne reste, ni ici, ni sur l'écran d'accueil. Au lancement, « pas
 * encore de session » n'est pas une déconnexion. Rend le compte suivi.
 */
export async function followAccount(session: SessionView | null): Promise<string | null> {
  const next = session ? `${session.serverUrl}|${session.userId}` : null;
  if (next === owner) return owner;
  owner = next;
  const storage = await storageReady();
  const kept = listeningOwner(storage);
  if (kept !== null && kept !== next && next === owner) {
    storage.removeItem(WIDGET_KEY);
    octaveWidget.clear();
  }
  return owner;
}

/** Un titre de plus, une autre liste : l'écoute se note. Jamais au fil de la position. */
let noted: string | null = null;
async function noteTitle(): Promise<void> {
  const { snapshot, launch, position } = musicView.get();
  const mark = snapshot.current ? `${launch}|${snapshot.current.key}` : null;
  if (mark === noted) return;
  noted = mark;
  const storage = octaveStorage();
  const door = mark ? await whenCoreDoorSettled() : null;
  if (!door || !storage || !owner) return;
  const saved = await askCore(door, { domain: "octave", type: "liveSave", hasCurrent: true, positionMs: position.positionMs, max: KEPT_TRACKS });
  if (!saved.ok || !saved.data || !owner) return;
  const first = recentPlaylists()[0];
  if (keepListening(storage, owner, saved.data).recent[0] !== first) moved();
}

/** Une autre playlist vient d'être lancée : elle passe devant sur l'écran d'accueil. */
let order = 0;
const watchers = new Set<() => void>();
const moved = (): void => {
  order += 1;
  watchers.forEach((tell) => tell());
};
export const recentOrder = {
  get: (): number => order,
  subscribe: (tell: () => void): (() => void) => {
    watchers.add(tell);
    return () => { watchers.delete(tell); };
  },
};

/** Rend la fonction qui arrête. */
export const followListening = (): (() => void) => musicView.subscribe(() => void noteTitle());

/** Les playlists de ce compte vont sur l'écran d'accueil ; faux : on ne sait pas encore à qui elles sont. */
export function mayGivePlaylists(): boolean {
  const storage = octaveStorage();
  if (!storage || !owner) return false;
  claimWidget(storage, owner);
  return true;
}

export const recentPlaylists = (): string[] => {
  const storage = octaveStorage();
  return (storage && owner && readListening(storage, owner)?.recent) || [];
};

/** « Reprendre » : ce qui est en pause repart ; sinon la dernière écoute revient, au titre que le widget montre. Faux : plus rien à reprendre. */
export async function resumeListening(): Promise<boolean> {
  if (!(await openMusic())) return false;
  const { snapshot } = musicView.get();
  if (snapshot.current) {
    if (!snapshot.wantsPlay) music.toggle();
    return true;
  }
  const door = await whenCoreDoorSettled();
  const storage = octaveStorage();
  const kept = storage && owner ? readListening(storage, owner)?.playback : null;
  if (!door || !kept) return false;
  const back = await askCore(door, { domain: "octave", type: "liveRestore", saved: atTrack(kept, await octaveWidget.lastKey()) });
  if (!back.ok || !back.data.restored) return false;
  await askCore(door, { domain: "octave", type: "player", do: "resume" });
  return true;
}
