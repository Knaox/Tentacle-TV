/**
 * LA SOIRÉE de cet appareil, telle que le moteur la tient (`core/…/watch_together`) : la salle, son chat, l'affinité. Ici, ce
 * qu'il en a dit en dernier, pour les écrans. Aucune règle : qui est là, ce qui se lance, qui attend, il l'a décidé.
 */
import { useSyncExternalStore } from "react";
import type { WtAffinityView } from "@tentacle-tv/core/generated/WtAffinityView";
import type { WtChatView } from "@tentacle-tv/core/generated/WtChatView";
import type { WtSessionView } from "@tentacle-tv/core/generated/WtSessionView";

export interface RoomViews {
  /** `null` : pas de soirée possible ici (rien d'ouvert, ou rien de su). */
  session: WtSessionView | null;
  chat: WtChatView | null;
  affinity: WtAffinityView | null;
}

const NOTHING: RoomViews = { session: null, chat: null, affinity: null };

let views = NOTHING;
const listeners = new Set<() => void>();

const subscribe = (listener: () => void): (() => void) => {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
};

export function showRoom(change: Partial<RoomViews>): void {
  views = { ...views, ...change };
  listeners.forEach((tell) => tell());
}

export function forgetRoom(): void {
  if (views !== NOTHING) showRoom(NOTHING);
}

export const readRoom = (): RoomViews => views;

const session = () => views.session;
const chat = () => views.chat;
const affinity = () => views.affinity;

export const useRoomSession = () => useSyncExternalStore(subscribe, session, session);
export const useRoomChat = () => useSyncExternalStore(subscribe, chat, chat);
export const useAffinityView = () => useSyncExternalStore(subscribe, affinity, affinity);
