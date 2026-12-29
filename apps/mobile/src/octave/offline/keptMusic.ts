/**
 * Octave (mobile) — la musique GARDÉE sur ce téléphone, telle que le MOTEUR la dit (`octave.kept`, `core/…/octave/offline/book`) :
 * l'état de chaque titre gardé, sa pochette sur le disque, ce qui est gardé en entier. Un tableau qui se lit sans attendre : une
 * rangée se dessine d'après lui, un évènement n'en change que les titres qu'il nomme. Aucune règle ici.
 *
 * Ouvert au premier abonnement (Octave, l'entrée de la musique gardée) : jamais pour qui n'en a pas l'usage.
 */
import { askCore, onCoreDoorReady } from "@tentacle-tv/api-client";
import type { CoreDoor } from "@tentacle-tv/core";
import type { KeptNews } from "@tentacle-tv/core/generated/octave/KeptNews";
import type { KeptRowMark } from "@tentacle-tv/core/generated/octave/KeptRowMark";

const marks = new Map<string, KeptRowMark>();
/** L'adresse d'une pochette chez le serveur → la même, sur l'appareil. */
let covers: Map<string, string> | null = new Map();
let holding: ReadonlySet<string> = new Set();
let any = false;
let running = false;

const listeners = new Set<() => void>();
let started = false;

function take(news: KeptNews, whole: boolean): void {
  if (whole) marks.clear();
  for (const mark of news.marks) {
    const before = marks.get(mark.key);
    if (before?.cover !== mark.cover || before?.address !== mark.address) covers = null;
    marks.set(mark.key, mark);
  }
  for (const key of news.gone) if (marks.delete(key)) covers = null;
  if (news.holding) holding = new Set(news.holding);
  any = news.any;
  running = news.running;
  for (const listener of [...listeners]) listener();
}

async function open(door: CoreDoor): Promise<void> {
  const told = await askCore(door, { domain: "octave", type: "kept", what: "marks" });
  if (told.ok && told.data.what === "marks") take(told.data.told, true);
}

function start(): void {
  if (started) return;
  started = true;
  onCoreDoorReady((door) => {
    door.subscribe((event) => {
      if (event.domain === "octave" && event.type === "kept") take(event.news, false);
    });
    void open(door);
  });
}

/** L'abonnement des vues : le premier ouvre le carnet du moteur. */
export function subscribeKeptMusic(listener: () => void): () => void {
  start();
  listeners.add(listener);
  return () => { listeners.delete(listener); };
}

/** Où en est la copie de ce titre ; `null` : rien de lui sur l'appareil. */
export const keptMark = (key: string): KeptRowMark | null => marks.get(key) ?? null;
/** Sa copie est là, entière : il se lit sans réseau. */
export const isKept = (key: string): boolean => marks.get(key)?.stage === "complete";
/** Un album, une playlist gardés en entier (leur clé). */
export const keepsCollection = (key: string): boolean => holding.has(key);
export const keepsSomeMusic = (): boolean => any;
/** Des titres partent en ce moment, ou attendent leur tour. */
export const keptIsMoving = (): boolean => running;

/** La pochette gardée pour cette adresse du serveur, ou `null`. */
export function keptCoverForUrl(url: string | null | undefined): string | null {
  if (!url) return null;
  covers ??= new Map([...marks.values()].flatMap(({ address, cover }) => (address && cover ? [[address, cover] as const] : [])));
  return covers.get(url) ?? null;
}
