/**
 * LES MESSAGES DE L'ADMINISTRATEUR, tels que le moteur les tient (`core/…/session/admin_messages.rs`) : trois au plus, leur temps,
 * ce qui le suspend. Avec un serveur Tentacle comme en direct chez Jellyfin. Ici on les reçoit, et on dit quand le doigt en tient
 * un ou en ferme un.
 */
import { useEffect, useState } from "react";
import { askCore, onCoreDoorReady, readyCoreDoor, useCoreEvent } from "@tentacle-tv/api-client";
import type { SessionIntent } from "@tentacle-tv/core/generated/SessionIntent";
import type { ShownAdminMessage } from "@tentacle-tv/core/generated/ShownAdminMessage";

export interface AdminMessages {
  shown: readonly ShownAdminMessage[];
  /** Quand le moteur l'a dit : ce qui reste à chacun se compte depuis. */
  at: number;
}

const NONE: AdminMessages = { shown: [], at: 0 };

export function useAdminMessages(): AdminMessages {
  const [said, setSaid] = useState(NONE);
  useCoreEvent("session", "adminMessages", ({ messages }) => setSaid({ shown: messages, at: Date.now() }));
  // Un message arrivé avant que l'écran n'écoute.
  useEffect(() => onCoreDoorReady((door) => void askCore(door, { domain: "session", type: "adminMessages" }).then((answer) => {
    if (answer.ok && answer.data.length > 0) setSaid((now) => (now === NONE ? { shown: answer.data, at: Date.now() } : now));
  })), []);
  return said;
}

type Gesture = Extract<SessionIntent, { type: "adminMessageHold" | "adminMessageClose" }>;

/** Tenir, lâcher, fermer. */
export function tellAdminMessage(gesture: Gesture): void {
  const door = readyCoreDoor();
  if (door) void askCore(door, { domain: "session", ...gesture });
}
