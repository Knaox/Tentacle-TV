import type { WebSocket } from "@fastify/websocket";
import { invalidateByCarousel } from "./jellyfinCache";
import type { WtServerMessage } from "./watchTogether/protocol";
import {
  FAMILY_PROFILE_ENDED_CLOSE_CODE,
  type FamilyProfileEndReason,
  type FamilyWsMessage,
} from "../family/familyProtocol";
import type { AccountAccessWsMessage } from "../accountAccess/accountAccessContract";
import type { ClientFetchJob } from "../plugins/runtime/pluginClientFetch";
import { bindDeviceSocket, deviceKeyOfSocket, deviceSocketsOf, unbindDeviceSocket } from "./wsDeviceSockets";

export { deviceKeyOfSocket, isDeviceOnline, onDevicePresenceChange } from "./wsDeviceSockets";

/** Carousel identifiers for home:update events. */
export type CarouselId = string;

/** Messages sent from the server to clients.
 *  `pong` porte optionnellement l'echo `t` du ping client et `serverTime`
 *  (Date.now() serveur) — utilisés par Watch Together pour l'offset d'horloge. */
export type WsServerMessage =
  | { type: "auth_ok" }
  | { type: "auth_error"; reason: string }
  | { type: "pong"; t?: number; serverTime?: number }
  | { type: "home:update"; carousel: CarouselId; action: "refresh" }
  | { type: "notifications:update"; action: "refresh" }
  /** Poussé à un appareil dont le jumelage vient d'être révoqué : la TV/le
   *  mobile doit se déconfigurer et revenir à l'écran de jumelage. */
  | { type: "session:revoked" }
  /** Snapshot de page reco reconstruit : le client refait sa requête en silence. */
  | { type: "reco:update" }
  /** Un autre appareil du compte a enregistré ses préférences (doublon du
   *  membre de packages/shared, les deux vivent côte à côte). */
  | { type: "preferences:update"; scope: "home-layout" | "reco-settings" | "hints" | "still-watching" }
  /** La Famille : relire (`family:update`), ou la fin d'une session de profil
   *  de TV (`family:profile-ended`, puis fermeture 4010). */
  | FamilyWsMessage
  /** L'accès du compte vient de changer (désactivé, hors plage, rouvert) — § 9.1. */
  | AccountAccessWsMessage
  /** Les droits du compte viennent de changer (politique Jellyfin écrite par Tentacle ou
   *  constatée changée) : relire ce qu'on montre — capacité `rights.live`. */
  | { type: "rights:changed" }
  /** Octave : les évènements `music:*` (contrat `MusicEvent`, packages/shared/src/music/musicEvents.ts). */
  | ({ type: `music:${string}` } & Record<string, unknown>)
  /** Une requête qu'une extension confie à CET appareil (`client.fetch`, pluginClientFetch.ts). */
  | ClientFetchJob
  | WtServerMessage;

/** Map of userId -> active WebSocket connections */
const connections = new Map<string, Set<WebSocket>>();

/** Les sockets par appareil (hash du jeton) vivent dans `wsDeviceSockets.ts` :
 *  la révocation d'un jumelage y cible UNE socket d'appareil, Watch Together y
 *  lit l'adhésion par appareil. */

/**
 * Au plus une annonce par (compte, rangée) toutes les 5 s — mais jamais une
 * annonce PERDUE : celle qui tombe dans la fenêtre part à sa fin, une seule
 * fois, quel que soit le nombre de celles qu'elle absorbe. Avant, elle était
 * jetée : un titre arrivé, puis son affiche trois secondes plus tard, et la
 * rangée gardait la carte sans image jusqu'au changement de page.
 */
const DEBOUNCE_MS = 5_000;
/** Un film qui AVANCE se redit toutes les dix secondes au plus tôt, et chaque appareil du compte relisait « Reprendre » et
 *  « Prochains épisodes » à chaque fois. Une barre d'avancement se contente d'une demi-minute ; un arrêt, un « vu » partent
 *  toujours dans les cinq secondes, et emportent l'annonce qui attendait. */
const PLAYING_MS = 30_000;
const lastEmit = new Map<string, number>();
const trailing = new Map<string, { at: number; timer: ReturnType<typeof setTimeout> }>();

/** Émet tout de suite, ou programme l'émission de fin de fenêtre. `emit` relit
 *  les connexions au moment de partir : une socket fermée entre-temps n'est pas visée. */
function emitDebounced(userId: string, carousel: string, emit: () => void, windowMs = DEBOUNCE_MS): void {
  const key = `${userId}:${carousel}`;
  const at = (lastEmit.get(key) ?? 0) + windowMs;
  const waiting = trailing.get(key);
  // Celle qui attend part au plus tard quand celle-ci partirait : elle la porte.
  if (waiting && waiting.at <= at) return;
  if (waiting) clearTimeout(waiting.timer);
  const leave = (): void => {
    trailing.delete(key);
    lastEmit.set(key, Date.now());
    emit();
  };
  const wait = at - Date.now();
  if (wait <= 0) leave();
  else trailing.set(key, { at, timer: setTimeout(leave, wait) });
}

/** Periodically clean stale debounce entries (every 5 min) */
setInterval(() => {
  const cutoff = Date.now() - 60_000;
  for (const [key, ts] of lastEmit) {
    if (ts < cutoff && !trailing.has(key)) lastEmit.delete(key);
  }
}, 5 * 60_000);

/** L'annonce d'une rangée à toutes les connexions d'un compte, telles qu'elles sont à l'instant. */
function emitCarousel(userId: string, carousel: CarouselId): void {
  const set = connections.get(userId);
  if (!set) return;
  const msg: WsServerMessage = { type: "home:update", carousel, action: "refresh" };
  for (const ws of set) send(ws, msg);
}

function send(ws: WebSocket, msg: WsServerMessage): void {
  if (ws.readyState === 1 /* OPEN */) {
    ws.send(JSON.stringify(msg));
  }
}

// ── Presence (Watch Together) ──

export type PresenceListener = (userId: string, online: boolean) => void;
const presenceListeners: PresenceListener[] = [];

/** Notifié quand un utilisateur passe 0→1 connexion (online) ou 1→0 (offline). */
export function onPresenceChange(listener: PresenceListener): void {
  presenceListeners.push(listener);
}

function emitPresence(userId: string, online: boolean): void {
  for (const l of presenceListeners) {
    try {
      l(userId, online);
    } catch (err) {
      console.error("[wsManager] presence listener error:", err);
    }
  }
}

export function isUserOnline(userId: string): boolean {
  return (connections.get(userId)?.size ?? 0) > 0;
}

// ── Connection lifecycle ──

export function addConnection(userId: string, ws: WebSocket, tokenHash?: string): void {
  let set = connections.get(userId);
  if (!set) {
    set = new Set();
    connections.set(userId, set);
  }
  const wasOffline = set.size === 0;
  set.add(ws);
  if (wasOffline) emitPresence(userId, true);

  if (tokenHash) bindDeviceSocket(userId, ws, tokenHash);
}

export function removeConnection(userId: string, ws: WebSocket, tokenHash?: string): void {
  const set = connections.get(userId);
  if (set) {
    set.delete(ws);
    if (set.size === 0) {
      connections.delete(userId);
      emitPresence(userId, false);
    }
  }

  if (tokenHash) unbindDeviceSocket(userId, ws, tokenHash);
}

/** Révocation d'un appareil appairé : pousse `session:revoked` à sa/ses
 *  socket(s) puis les ferme, forçant la TV/le mobile à se déconfigurer
 *  immédiatement (sinon la détection ne survient que passivement, au prochain
 *  échec d'auth — jamais si l'appareil reste inactif sur un écran en cache). */
export function revokeDeviceByTokenHash(tokenHash: string): void {
  const dset = deviceSocketsOf(tokenHash);
  for (const ws of dset) {
    send(ws, { type: "session:revoked" });
    if (ws.readyState === 1 /* OPEN */) ws.close(4009, "Device revoked");
  }
}

/** La Famille : la session de PROFIL d'une TV vient de cesser — la TV revient
 *  à « Qui regarde ? » (elle ne se déjumelle pas : ce n'est pas
 *  `session:revoked`). Poussé puis fermé (4010). */
export function endProfileSessionSockets(tokenHash: string, reason: FamilyProfileEndReason): void {
  const dset = deviceSocketsOf(tokenHash);
  for (const ws of dset) {
    send(ws, { type: "family:profile-ended", reason });
    if (ws.readyState === 1 /* OPEN */) ws.close(FAMILY_PROFILE_ENDED_CLOSE_CODE, "Profile session ended");
  }
}

/** Les sockets d'un jeton qui ne vaut plus session (l'échange du jumelage
 *  d'une TV contre son jeton « profils seuls ») : fermées sans un mot — la TV
 *  qui vient de l'échanger les a déjà quittées. */
export function closeDeviceSockets(tokenHash: string, code: number, reason: string): void {
  const dset = deviceSocketsOf(tokenHash);
  for (const ws of dset) if (ws.readyState === 1 /* OPEN */) ws.close(code, reason);
}

/** Toutes les sockets d'un COMPTE fermées (compte bloqué, après l'annonce `account:access`). */
export function closeUserSockets(userId: string, code: number, reason: string): void {
  const set = connections.get(userId);
  if (!set) return;
  for (const ws of [...set]) if (ws.readyState === 1 /* OPEN */) ws.close(code, reason);
}

/** Les comptes qui ont au moins une socket ouverte. */
export function connectedUserIds(): string[] {
  return [...connections.keys()];
}

// ── Broadcasting ──

/** Send a carousel refresh event to a specific user.
 *  Invalide aussi le cache backend des routes Jellyfin associées — sinon le
 *  refetch déclenché par le client retomberait sur une réponse cachée stale. */
export function broadcastToUser(userId: string, carousel: CarouselId, windowMs?: number): void {
  invalidateByCarousel(carousel);
  if (!connections.has(userId)) return;
  emitDebounced(userId, carousel, () => emitCarousel(userId, carousel), windowMs);
}

/** Une lecture du compte avance : « Reprendre » suivra (`PLAYING_MS`). */
export function broadcastPlaying(userId: string): void {
  broadcastToUser(userId, "continue_watching", PLAYING_MS);
}

/** Send a carousel refresh event to all connected users.
 *  Invalide aussi le cache backend (toutes plateformes vont refetch — autant
 *  ne pas leur servir une version stale). */
export function broadcastAll(carousel: CarouselId): void {
  invalidateByCarousel(carousel);
  for (const userId of connections.keys()) {
    emitDebounced(userId, carousel, () => emitCarousel(userId, carousel));
  }
}

/** Envoi direct d'un message arbitraire à toutes les connexions d'un user.
 *  Contrairement à broadcastToUser : pas de debounce, pas d'invalidation de
 *  cache — utilisé par Watch Together (états de room, invitations).
 *  `exceptTokenHash` : les sockets de CET appareil (celui qui vient d'écrire)
 *  sont sautées — il n'a rien à relire, et un refetch écraserait son
 *  optimiste. Le web envoie le même jeton en cookie et sur le socket ; les
 *  onglets d'un même navigateur partagent ce jeton et sont exclus ensemble.
 *  `exceptSocket` : LA connexion qui vient d'écrire (relais Watch Together) —
 *  plus fin que le jeton : deux onglets d'un même navigateur partagent le
 *  jeton, pas la socket, et chacun tient son propre lecteur. */
export function sendToUser(
  userId: string,
  msg: WsServerMessage,
  opts?: { exceptTokenHash?: string; exceptSocket?: WebSocket },
): void {
  const set = connections.get(userId);
  if (!set) return;
  const skip = opts?.exceptTokenHash ? deviceSocketsOf(opts.exceptTokenHash) : undefined;
  for (const ws of set) {
    if (ws === opts?.exceptSocket || skip?.has(ws)) continue;
    send(ws, msg);
  }
}

/** Number of connected users (for health/debug). */
export function getConnectionCount(): number {
  let total = 0;
  for (const set of connections.values()) total += set.size;
  return total;
}

/** Watch Together (1.31.1) : les seules sockets du compte ouvertes par ces
 *  APPAREILS (hash de leur jeton) — l'adhésion à une salle est par appareil.
 *  `exceptSocket` : la connexion qui vient d'écrire (relais des refus). */
export function sendToDevices(
  deviceKeys: Iterable<string>,
  msg: WsServerMessage,
  opts?: { exceptSocket?: WebSocket },
): void {
  for (const key of deviceKeys) {
    for (const ws of deviceSocketsOf(key)) {
      if (ws !== opts?.exceptSocket) send(ws, msg);
    }
  }
}

/** Watch Together (1.31.1) : les sockets du compte qui n'appartiennent PAS à ces
 *  appareils — l'avis « groupe en cours sur un autre appareil ». */
export function sendToOtherDevices(userId: string, deviceKeys: ReadonlySet<string> | ReadonlyMap<string, unknown>, msg: WsServerMessage): void {
  const set = connections.get(userId);
  if (!set) return;
  for (const ws of set) {
    const key = deviceKeyOfSocket(ws);
    if (key !== undefined && deviceKeys.has(key)) continue;
    send(ws, msg);
  }
}
