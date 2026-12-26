/**
 * « QUI REGARDE ? » À L'OUVERTURE, côté app : l'écran montré, ou non. LE MOTEUR tient la question (`family/who`) : une fois
 * par lancement, d'après l'appareil d'abord, le serveur ensuite. Ici, on lui demande, et on retient ce qu'il a dit.
 * Module PUR (le moteur est passé) : testé sous vitest.
 */
import type { WhoBoard } from "@tentacle-tv/core/generated/WhoBoard";
import type { WhoFresh } from "@tentacle-tv/core/generated/WhoFresh";
import type { WhoOpening } from "@tentacle-tv/core/generated/WhoOpening";

export interface WhoGate {
  /** `asking` : pas encore tranché ; `open` : l'écran est là ; `closed` : l'app. */
  phase: "asking" | "open" | "closed";
  board: WhoBoard | null;
}

export interface GateAsks {
  opening: (quiet: boolean) => Promise<WhoOpening | null>;
  fresh: () => Promise<WhoFresh | null>;
}

const FIRST: WhoGate = { phase: "asking", board: null };
let gate: WhoGate = FIRST;
/** Une demande plus récente rend la précédente muette. */
let turn = 0;
/** Un profil s'ouvre, ou son code se tape : une liste fraîche ne remplace plus ce qu'on touche. */
let busy = false;
const readers = new Set<() => void>();

function put(next: WhoGate): void {
  if (gate.phase === next.phase && gate.board === next.board) return;
  gate = next;
  for (const reader of readers) reader();
}

export const readWhoGate = (): WhoGate => gate;

export function subscribeWhoGate(reader: () => void): () => void {
  readers.add(reader);
  return () => { readers.delete(reader); };
}

export function holdWhoGate(on: boolean): void {
  busy = on;
}

/** Au lancement, et à chaque session posée. Déjà tranchée, le moteur le dit aussitôt : rien ne se montre. */
export async function askWhoGate(asks: GateAsks, quiet: boolean): Promise<void> {
  // L'écran est déjà là : c'est lui qu'on quitte en choisissant.
  if (gate.phase === "open") return;
  const mine = ++turn;
  const opening = await asks.opening(quiet);
  if (mine !== turn) return;
  // Pas de moteur : l'app s'ouvre. La session d'avant pas encore relue : elle le dira (`session/changed`).
  if (opening && !opening.known) return;
  put(opening?.asks ? { phase: "open", board: opening.board } : { phase: "closed", board: null });
  if (!opening?.follow) return;
  const fresh = await asks.fresh();
  if (mine !== turn || !fresh) return;
  if (readWhoGate().phase === "open" ? !busy : fresh.imposes) put({ phase: "open", board: fresh.board });
}

/** Relue pendant qu'on la montre (un profil retiré, un code bloqué). */
export function renewWhoGate(board: WhoBoard): void {
  if (gate.phase === "open") put({ phase: "open", board });
}

/** Un profil est ouvert, ou l'on continue sans choisir. */
export function closeWhoGate(): void {
  turn += 1;
  busy = false;
  put({ phase: "closed", board: null });
}

/** Tests seulement. */
export function resetWhoGate(): void {
  turn += 1;
  busy = false;
  gate = FIRST;
  readers.clear();
}
