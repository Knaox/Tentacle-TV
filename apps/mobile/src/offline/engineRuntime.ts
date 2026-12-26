/**
 * Le hors ligne du mobile, tenu par le MOTEUR : c'est lui qui ouvre la base des titres gardés
 * (`Documents/offline/tentacle-offline.db`, celle des versions d'avant), qui décide des transferts et qui
 * purge. Ici, ce qu'il ne peut pas faire seul : dire où est la base, mener les transferts qu'il demande
 * (`engine/transferPilot.ts`), et tenir l'app en vie pendant ce temps (`backgroundTransfers.ts`).
 *
 * ⚠️ Un seul maître : plus rien en JavaScript n'ouvre cette base. Deux SQLite dans le même processus ne
 * voient pas les verrous l'un de l'autre.
 */
import { onCoreDoorReady } from "@tentacle-tv/api-client";
import type { OfflineEngineLimits } from "@tentacle-tv/core/generated/OfflineEngineLimits";
import type { OfflineEvent } from "@tentacle-tv/core/generated/OfflineEvent";
import { publicLog } from "../../modules/offline-storage/publicLog";
import { setExcludedFromBackup } from "../../modules/offline-storage";
import { getAppSession, onSessionChange } from "../session/appSession";
import { onEngineBusy, onEngineHeld, onEngineProgress, onEngineQueueChanged, setPauseAllHandler, stopBackgroundTransfers } from "./backgroundTransfers";
import { askOffline, askOfflineNow, setOfflineGate, tellOffline } from "./engine/askOffline";
import { prepareOfflineRoot } from "./engine/deviceFiles";
import { engineStatus, loadSettings, refreshMirror } from "./engine/mirror";
import { finalizeTransfer, signalTransfer, startTransfer, traceUnexpected } from "./engine/transferPilot";
import { engineLimits } from "./engineLimits";
import { runHevcRepair } from "./hevcRepair";

export const DB_FILE_NAME = "tentacle-offline.db";

export type OfflineProgress = Omit<Extract<OfflineEvent, { type: "progress" }>, "type">;

const changedListeners = new Set<() => void>();
const progressListeners = new Set<(payload: OfflineProgress) => void>();
const playbackListeners = new Set<() => void>();

function subscribe<T>(listeners: Set<T>, listener: T): () => void {
  listeners.add(listener);
  return () => void listeners.delete(listener);
}

/** « Quelque chose a changé » : la liste est déjà relue quand l'écouteur est prévenu. */
export const subscribeOfflineChanged = (listener: () => void): (() => void) => subscribe(changedListeners, listener);

/** Progression d'un transfert (déjà étranglée par le moteur). */
export const subscribeOfflineProgress = (listener: (payload: OfflineProgress) => void): (() => void) => subscribe(progressListeners, listener);

/** La progression LOCALE d'une lecture a changé : listes et états se relisent — jamais la source du lecteur. */
export const subscribeOfflinePlaybackChanged = (listener: () => void): (() => void) => subscribe(playbackListeners, listener);

const tellAll = (listeners: Set<() => void>): void => {
  for (const listener of [...listeners]) listener();
};

async function onChanged(): Promise<void> {
  await refreshMirror();
  onEngineQueueChanged(engineStatus()?.pending ?? 0);
  tellAll(changedListeners);
}

function hear(event: OfflineEvent, root: string): void {
  switch (event.type) {
    case "transfer":
      return startTransfer(event);
    case "signal":
      return signalTransfer(event);
    case "finalize":
      return finalizeTransfer(event);
    case "progress":
      for (const listener of [...progressListeners]) listener(event);
      return onEngineProgress(event);
    case "changed":
      // Une fin de transfert en est un : certaines opérations du système remettent cet attribut à zéro.
      setExcludedFromBackup(root, true);
      void onChanged();
      return;
    case "playbackChanged":
      void refreshMirror().then(() => tellAll(playbackListeners));
      return;
    case "busy":
      return onEngineBusy(event.busy);
    case "held":
      return onEngineHeld(event);
    case "unexpected":
      return traceUnexpected(event);
  }
}

let opened: Promise<boolean> | null = null;

/** Ouvre la base au nom de l'appareil. Personne n'est connecté, ou elle ne répond pas : faux, et on réessaiera. */
async function open(): Promise<boolean> {
  if (getAppSession().mode === null) return false;
  try {
    const root = prepareOfflineRoot();
    // Un rechargement du JavaScript laisse le moteur ouvert, ses transferts sans pilote : on repart de la base.
    await askOfflineNow({ domain: "offline", type: "engineClose" });
    const status = await askOfflineNow({
      domain: "offline",
      type: "engineOpen",
      dbPath: `${root}/${DB_FILE_NAME}`,
      mediaRoot: root,
      limits: engineLimits(),
    });
    const { found, saved, climbDeferred, rebuilt } = status.opening;
    if (saved || climbDeferred || rebuilt) publicLog("hors-ligne-fond", `base ouverte : palier ${found}, copie ${saved}, montée remise ${climbDeferred}, refaite ${rebuilt}`);
    return true;
  } catch (error) {
    publicLog("hors-ligne-fond", `la base ne s'ouvre pas (${error instanceof Error ? error.message : "inconnu"})`, "warn");
    return false;
  }
}

/** La base est ouverte. Une seule ouverture à la fois ; un échec se retente à la demande suivante. */
function whenOpen(): Promise<boolean> {
  opened ??= open().then((ok) => {
    if (!ok) opened = null;
    return ok;
  });
  return opened;
}

let ready: Promise<void> | null = null;

/** La base est ouverte, ses réglages et sa liste sont lus — ou elle ne s'ouvre pas, et il n'y a rien à montrer. */
export function whenOfflineReady(): Promise<void> {
  ready ??= start().then((ok) => {
    if (!ok) ready = null;
  });
  return ready;
}

async function start(): Promise<boolean> {
  if (!(await whenOpen())) return false;
  await loadSettings().catch(() => undefined);
  tellAll(settingsListeners);
  pushEngineLimits();
  await onChanged();
  // Le disque est toujours là, même hors ligne : l'espace se recale, les restes d'un arrêt s'effacent.
  tellOffline({ domain: "offline", type: "repairUsage", removeOrphans: true });
  runHevcRepair();
  return true;
}

const settingsListeners = new Set<() => void>();
/** Les réglages de la base viennent d'être lus. */
export const onOfflineSettingsLoaded = (listener: () => void): (() => void) => subscribe(settingsListeners, listener);

/** Suit le moteur et ouvre la base dès qu'une session existe. Une fois par lancement (`core/coreBoot.ts`). */
export function followEngineOffline(): void {
  setOfflineGate(whenOpen);
  setPauseAllHandler(() => void askOffline({ domain: "offline", type: "pauseAll" }).catch(() => undefined));
  onCoreDoorReady((door) => {
    const root = prepareOfflineRoot();
    door.subscribe((event) => {
      if (event.domain === "offline") hear(event, root);
    });
    void whenOfflineReady();
  });
  onSessionChange(({ identity }) => {
    if (!identity) return;
    // Un autre compte, un profil, plus personne : à qui appartient ce qui se montre se relit au moteur.
    if (opened === null) void whenOfflineReady();
    else followAccount();
  });
}

function followAccount(): void {
  void askOffline({ domain: "offline", type: "engineRefreshProvider" })
    .catch(() => undefined)
    .then(onChanged);
}

let pushed: OfflineEngineLimits | null = null;

/** Dit au moteur ce que la plateforme permet maintenant (réseau, app derrière). Sans changement : rien. */
export function pushEngineLimits(): void {
  const limits = engineLimits();
  if (pushed !== null && JSON.stringify(pushed) === JSON.stringify(limits)) return;
  pushed = limits;
  tellOffline({ domain: "offline", type: "engineLimits", limits });
}

/** Déconnexion, vidage du cache : le service, la notification et l'anti-veille sont rendus. */
export const stopOfflineRuntime = (): void => stopBackgroundTransfers();
