/**
 * LA SESSION DE L'APP, telle que le moteur l'a écrite — une seule lecture pour toute l'app : par quel
 * serveur, au nom de qui, avec quel jeton. Le moteur est seul à l'écrire (`core/engineKeys.ts`) ; ici on
 * la relit, et on dit ce qui a changé. Rien ne redémarre : passer d'un serveur Tentacle à un Jellyfin en
 * direct, ou d'un compte à l'autre, se fait app ouverte.
 *
 * Module PUR (ni React Native ni Expo) : testé sous vitest.
 */
import type { StorageAdapter } from "@tentacle-tv/api-client";
import { parseStoredUser } from "../auth/storedUser";

/** Écrite par le moteur (`session/store.rs`) : sa présence dit que la session est EN DIRECT. */
export const DIRECT_SESSION_KEY = "tentacle_direct_session";

export interface AppSession {
  /** `null` : personne n'est connecté. */
  mode: "server" | "direct" | null;
  /** Le serveur Tentacle réglé — gardé après une déconnexion ; `null` en direct : il n'y en a pas. */
  serverUrl: string | null;
  /** Le Jellyfin d'une session directe, et l'identité d'appareil à laquelle son jeton est lié. */
  jellyfinUrl: string | null;
  deviceId: string | null;
  token: string | null;
  userId: string | null;
}

/** Où joindre Jellyfin pour cette session : lui-même en direct, sinon le relais du serveur Tentacle ; vide sans session. */
export function jellyfinBaseOf(session: Pick<AppSession, "serverUrl" | "jellyfinUrl">): string {
  return session.jellyfinUrl ?? (session.serverUrl ? `${session.serverUrl.replace(/\/$/, "")}/api/jellyfin` : "");
}

/** Ce qui a changé d'une lecture à l'autre. */
export interface SessionChange {
  previous: AppSession;
  session: AppSession;
  /** Un autre serveur, un autre compte, ou plus personne : tout ce qui se montre est d'avant. */
  identity: boolean;
  /** Le jeton seul (reconnexion) : les requêtes se refont, l'écran reste. */
  token: boolean;
}

const NOBODY: AppSession = { mode: null, serverUrl: null, jellyfinUrl: null, deviceId: null, token: null, userId: null };

interface DirectMark {
  baseUrl: string;
  deviceId: string | null;
}

/** La marque d'une session directe ; `null` si elle est absente ou illisible. */
export function parseDirectMark(raw: string | null): DirectMark | null {
  if (!raw) return null;
  try {
    const mark = JSON.parse(raw) as { baseUrl?: unknown; deviceId?: unknown };
    if (typeof mark?.baseUrl !== "string" || mark.baseUrl === "") return null;
    return { baseUrl: mark.baseUrl, deviceId: typeof mark.deviceId === "string" ? mark.deviceId : null };
  } catch {
    return null;
  }
}

/**
 * La session d'après les clés de l'appareil. `engineMode` : ce que le moteur en a dit, une fois qu'il l'a
 * relue — il fait foi (une marque du direct peut ne plus valoir). `undefined` : il n'a pas encore parlé.
 */
export function readAppSession(storage: Pick<StorageAdapter, "getItem">, engineMode?: AppSession["mode"]): AppSession {
  const token = storage.getItem("tentacle_token") || null;
  const userId = parseStoredUser(storage.getItem("tentacle_user"))?.Id ?? null;
  const serverUrl = storage.getItem("tentacle_server_url") || null;
  const open = token !== null && userId !== null && engineMode !== null;
  const mark = parseDirectMark(storage.getItem(DIRECT_SESSION_KEY));
  if (open && mark && engineMode !== "server") {
    return { mode: "direct", serverUrl: null, jellyfinUrl: mark.baseUrl, deviceId: mark.deviceId, token, userId };
  }
  if (!open || !serverUrl) return { ...NOBODY, serverUrl };
  return { mode: "server", serverUrl, jellyfinUrl: null, deviceId: null, token, userId };
}

let storage: Pick<StorageAdapter, "getItem"> | null = null;
let engineMode: AppSession["mode"] | undefined;
let current: AppSession = NOBODY;
/** Avance à chaque changement d'identité ou de jeton : les clients se reconstruisent. */
let epoch = 0;
const readers = new Set<() => void>();
const followers = new Set<(change: SessionChange) => void>();

const same = (a: AppSession, b: AppSession): boolean => (Object.keys(a) as Array<keyof AppSession>).every((key) => a[key] === b[key]);
const identityOf = (session: AppSession): string => JSON.stringify([session.mode, session.mode === "direct" ? session.jellyfinUrl : session.serverUrl, session.userId]);

/** Relit la session et prévient de ce qui a changé. Sans effet quand rien n'a bougé. */
export function syncAppSession(said?: { engineMode: AppSession["mode"] }): AppSession {
  if (said) engineMode = said.engineMode;
  if (!storage) return current;
  const previous = current;
  const session = readAppSession(storage, engineMode);
  if (same(previous, session)) return current;
  current = session;
  epoch += 1;
  const identity = identityOf(previous) !== identityOf(session);
  const change: SessionChange = { previous, session, identity, token: previous.token !== session.token };
  // Ceux qui agissent d'abord (cache, sockets), puis ceux qui affichent.
  for (const follower of [...followers]) follower(change);
  for (const reader of [...readers]) reader();
  return current;
}

/** Au démarrage, une fois le stockage relu : la session d'avant, sans prévenir personne d'un changement. */
export function openAppSession(source: Pick<StorageAdapter, "getItem">): AppSession {
  storage = source;
  engineMode = undefined;
  current = readAppSession(source);
  epoch += 1;
  for (const reader of [...readers]) reader();
  return current;
}

export function getAppSession(): AppSession {
  return current;
}

export function getSessionEpoch(): number {
  return epoch;
}

/** Pour l'affichage (`useSyncExternalStore`). */
export function subscribeAppSession(listener: () => void): () => void {
  readers.add(listener);
  return () => void readers.delete(listener);
}

/** Pour agir : vider un cache, rouvrir une socket. */
export function onSessionChange(follower: (change: SessionChange) => void): () => void {
  followers.add(follower);
  return () => void followers.delete(follower);
}
