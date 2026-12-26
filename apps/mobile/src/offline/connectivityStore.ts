/**
 * La connexion de l'app, telle que le MOTEUR la voit (`connectivity`, core) : en ligne ou non, pourquoi, avec quels
 * mots, la qualité du lien, la base du serveur en migration. Un seul sondeur, le même que le bureau : ici on suit ce
 * qu'il dit, et on lui dit ce que lui ne peut pas voir — le réseau du téléphone, une requête du client TypeScript qui
 * échoue, ce qui joue. Aucune sonde ne part du JavaScript, aucune règle n'y est écrite.
 *
 * Le mode hors ligne à la main (`tentacle_offline_manual`) est écrit par le moteur seul (`core/engineKeys.ts`) ; il se
 * lit d'abord ici, au lancement, pour que le premier écran ne parte pas chercher en ligne.
 */
import { askCore, onCoreDoorReady, setNetworkSuspectListener, setOfflineHintSupplier, setRequestTimeoutMs, whenCoreDoorSettled, type StorageAdapter } from "@tentacle-tv/api-client";
import type { ConnectivityIntent } from "@tentacle-tv/core/generated/ConnectivityIntent";
import type { ConnectivityView } from "@tentacle-tv/core/generated/ConnectivityView";
import type { OfflineReason } from "@tentacle-tv/core/generated/OfflineReason";
import { getAppSession, onSessionChange, subscribeAppSession } from "../session/appSession";
import { startNetworkListeners } from "./connectivityListeners";
import type { NetworkType } from "./networkState";

export type { NetworkType } from "./networkState";
export type { OfflineReason };

export interface ConnectivitySnapshot extends ConnectivityView {
  /** Le réseau du téléphone, d'après expo-network. */
  networkType: NetworkType;
  /** Aucun serveur Tentacle entre l'app et Jellyfin. */
  jellyfinAlone: boolean;
}

const MANUAL_KEY = "tentacle_offline_manual";
/** La cadence du bureau, et jusqu'à Jellyfin : une panne de lui seul se voit au repos en moins de deux minutes. */
const START = { type: "start", onlineIntervalMs: 90_000, onlineFull: true } as const;
/** Un relais Wi-Fi ↔ cellulaire produit un « aucun réseau » de passage : on attend ce délai avant de le croire. */
const LINK_LOST_GRACE_MS = 1_500;
/** Un téléphone qui garde des titres préfère échouer vite (requêtes du client TypeScript). */
const REQUEST_TIMEOUT_MS = 12_000;
/** « Réessayer » : le moteur le borne à douze secondes, et répond avec le verdict. */
const RETRY_TIMEOUT_MS = 20_000;

/** Avant que le moteur ait parlé : rien n'est sondé, le serveur est tenu pour joignable. */
const UNHEARD: ConnectivityView = {
  state: "checking", manual: false, reachable: null, reason: null, case: null, copy: null, linkQuality: "fast",
  migration: null, migrationWords: null, retry: null,
};

let view: ConnectivityView = UNHEARD;
let networkType: NetworkType = "unknown";
const build = (): ConnectivitySnapshot => ({ ...view, networkType, jellyfinAlone: getAppSession().mode === "direct" });
let snapshot = build();
const listeners = new Set<() => void>();
const migrationListeners = new Set<() => void>();

const isOffline = (state: ConnectivityView["state"]): boolean => state === "offline-auto" || state === "offline-manual";

function publish(): void {
  snapshot = build();
  for (const listener of [...listeners]) listener();
}

function hear(next: ConnectivityView): void {
  // Le serveur vient de répondre, son retour attend sa confirmation : la cause d'hier se dit jusque-là.
  view = next.copy === null && isOffline(next.state) ? { ...next, case: view.case, copy: view.copy } : next;
  publish();
}

type Told = Exclude<ConnectivityIntent, { type: "start" | "probe" }>;
async function tell(intent: Told, timeoutMs?: number): Promise<void> {
  const door = await whenCoreDoorSettled();
  if (door) await askCore(door, { domain: "connectivity", ...intent }, timeoutMs);
}

/** Une fois le stockage relu, avant le moteur : l'app s'ouvre hors ligne si on l'y a laissée. */
export function openConnectivity(storage: Pick<StorageAdapter, "getItem">): void {
  if (storage.getItem(MANUAL_KEY) === "1") view = { ...UNHEARD, manual: true, state: "offline-manual" };
  publish();
}

/** Suit le sondeur du moteur, et le démarre dès que la porte est là. Une fois par lancement. */
export function followEngineConnectivity(): void {
  setRequestTimeoutMs(REQUEST_TIMEOUT_MS);
  setNetworkSuspectListener(reportPossibleOutage);
  // Une bascule confirmée coupe les réessais du client TypeScript déjà en vol.
  setOfflineHintSupplier(isOfflineMode);
  subscribeAppSession(publish);
  onSessionChange(({ identity, session }) => {
    if (identity && session.mode) void probeNow();
  });
  onCoreDoorReady((door) => {
    door.subscribe((event) => {
      if (event.domain !== "connectivity") return;
      if (event.type === "changed") hear(event.view);
      else for (const listener of [...migrationListeners]) listener();
    });
    void askCore(door, { domain: "connectivity", ...START }).then((answer) => {
      if (answer.ok) hear(answer.data);
    });
  });
}

/** Une sonde complète tout de suite. Rend ce qu'elle a trouvé : `reason` nul, tout répond ; `null`, pas de moteur. */
export async function probeNow(): Promise<ConnectivityView | null> {
  const door = await whenCoreDoorSettled();
  const answer = door && (await askCore(door, { domain: "connectivity", type: "probe" }));
  return answer?.ok ? answer.data : null;
}

/** « Réessayer » : rend la main avec le verdict, que la vue porte (`retry`, puis l'état). */
export const retryNow = (): Promise<void> => tell({ type: "retry" }, RETRY_TIMEOUT_MS);

/** Une requête du client TypeScript en échec réseau, 5xx ou délai. Le moteur espace les sondes. */
export function reportPossibleOutage(): void {
  void tell({ type: "suspect" });
}

/** Ce qui joue sur l'appareil : la sonde périodique se tait (règle : `core/…/connectivity/quiet.rs`). */
export function tellPlaying(playing: { keptVideo: boolean; music: boolean }): void {
  void tell({ type: "quiet", playing });
}

export const isOfflineMode = (): boolean => isOffline(snapshot.state);

/** Le hors ligne choisi. Montré aussitôt : avant de couper, le moteur prend une dernière photo de l'en ligne. */
export function setManualOffline(on: boolean): void {
  if (view.manual === on) return;
  if (on) hear({ ...view, manual: true, state: "offline-manual" });
  void tell({ type: "setManual", on });
}

/** Le réseau du téléphone, dit à l'app et au moteur. Rend le nettoyage. */
export function startConnectivityListeners(): () => void {
  let lost: ReturnType<typeof setTimeout> | null = null;
  let deviceOffline = false;
  const cancelLost = (): void => {
    if (lost !== null) clearTimeout(lost);
    lost = null;
  };
  const tellDevice = (online: boolean): void => {
    if (deviceOffline === !online) return;
    deviceOffline = !online;
    void tell({ type: "deviceOnline", online });
  };
  const stop = startNetworkListeners({
    onType: (next) => {
      if (next === networkType) return;
      networkType = next;
      publish();
    },
    onLinkLost: (graced) => {
      if (!graced) return tellDevice(false);
      lost ??= setTimeout(() => {
        lost = null;
        tellDevice(false);
      }, LINK_LOST_GRACE_MS);
    },
    onLinkBack: () => {
      cancelLost();
      tellDevice(true);
    },
    onNetworkChange: () => void probeNow(),
  });
  return () => {
    stop();
    cancelLost();
  };
}

export const getConnectivitySnapshot = (): ConnectivitySnapshot => snapshot;

export function subscribeConnectivity(listener: () => void): () => void {
  listeners.add(listener);
  return () => void listeners.delete(listener);
}

/** La base du serveur est prête après sa migration : tout se relit. */
export function onMigrationEnded(listener: () => void): () => void {
  migrationListeners.add(listener);
  return () => void migrationListeners.delete(listener);
}
