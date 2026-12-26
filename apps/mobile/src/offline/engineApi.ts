/**
 * La façade UNIQUE de l'interface vers les titres gardés. Le moteur tient la base et décide ; ici, ses
 * intentions sous les noms que les écrans emploient. Ce qui se LIT rend le dernier état connu
 * (`engine/mirror.ts`) ; ce qui AGIT part au moteur, qui annonce le changement.
 */
import type { OfflineEnqueueItemInput } from "@tentacle-tv/core/generated/OfflineEnqueueItemInput";
import type { OfflineEnqueueOutcome } from "@tentacle-tv/core/generated/OfflineEnqueueOutcome";
import type { OfflineListEntry } from "@tentacle-tv/core/generated/OfflineListEntry";
import type { OfflineLocalSource as EngineLocalSource } from "@tentacle-tv/core/generated/OfflineLocalSource";
import type { OfflineRemoveOutcome } from "@tentacle-tv/core/generated/OfflineRemoveOutcome";
import type { OfflineSyncResult } from "@tentacle-tv/core/generated/OfflineSyncResult";
import type { OfflineSyncScope } from "@tentacle-tv/core/generated/OfflineSyncScope";
import { askOffline, tellOffline } from "./engine/askOffline";
import { freeBytes } from "./engine/deviceFiles";
import { engineStatus, entriesOf, usedBytes } from "./engine/mirror";
import { whenOfflineReady } from "./engineRuntime";
import { clearNowPlaying } from "./nowPlaying";
import { clearProgress } from "@tentacle-tv/offline-core/react";

export { localExists, metaUri, readLocalJson, readLocalText } from "./engine/deviceFiles";

/** Un titre gardé, tel que le moteur le liste. */
export type OfflineEntry = OfflineListEntry;
export type EnqueueItemInput = OfflineEnqueueItemInput;
export type EnqueueOutcome = OfflineEnqueueOutcome;

export interface DiskInfo {
  freeBytes: number;
  usedBytes: number;
}

/** Une source locale, avec son URI `file://` sous le nom que le lecteur attend. */
export interface OfflineLocalSource extends EngineLocalSource {
  fileUri: string;
  subtitleUris: Array<{ uri: string; fileName: string }>;
}

/** Les titres gardés par ce compte, d'après la dernière liste du moteur (vide avant qu'il ait parlé). */
export const listOfflineEntries = (userId: string): OfflineEntry[] => entriesOf(userId);

/** La même, une fois la base ouverte : jamais « rien » pour « pas encore su ». */
export const readOfflineEntries = (userId: string): Promise<OfflineEntry[]> => whenOfflineReady().then(() => entriesOf(userId));

/** L'état d'un titre pour ce compte ; un profil ne voit rien de ce que garde le compte de l'appareil. */
export async function offlineStateForItem(userId: string, itemId: string): Promise<OfflineEntry | null> {
  await whenOfflineReady();
  return engineStatus()?.account === userId ? askOffline({ domain: "offline", type: "stateForItem", itemId }) : null;
}

/** Met le lot en file — ou le refuse en bloc faute de place. */
export async function keepOffline(items: EnqueueItemInput[]): Promise<EnqueueOutcome> {
  const outcome = await askOffline({ domain: "offline", type: "enqueue", items, freeBytes: freeBytes() });
  // La fiche, les affiches et les passages de ces titres, pris par le moteur pendant le transfert.
  if (outcome.accepted) tellOffline({ domain: "offline", type: "prepareOffline" });
  return outcome;
}

export const pauseTransfer = (fileId: number): void => tellOffline({ domain: "offline", type: "pause", fileId });
export const resumeTransfer = (fileId: number): void => tellOffline({ domain: "offline", type: "resume", fileId });
/** « Tout mettre en pause », et l'inverse : ne relance QUE ce que l'utilisateur avait mis en pause. */
export const pauseAllTransfers = (): void => tellOffline({ domain: "offline", type: "pauseAll" });
export const resumeAllTransfers = (): void => tellOffline({ domain: "offline", type: "resumeAll" });

export function cancelTransfer(fileId: number): void {
  tellOffline({ domain: "offline", type: "cancel", fileId });
  clearProgress(fileId);
}

/**
 * Retire ce titre pour le compte de l'appareil ; le fichier part avec le dernier compte qui le gardait.
 * (`_userId` : le moteur sait à qui il appartient ; les écrans pas encore refaits le donnent encore.)
 */
export async function removeOfflineEntry(_userId: string, fileId: number): Promise<OfflineRemoveOutcome> {
  const outcome = await askOffline({ domain: "offline", type: "remove", fileId });
  clearProgress(fileId);
  return outcome;
}

export const setAutoDeleteAfterWatch = (fileId: number, enabled: boolean, delayMinutes: number): void =>
  tellOffline({ domain: "offline", type: "setAutoDelete", fileId, enabled, delayMinutes });

export const offlineDiskInfo = (): DiskInfo => ({ freeBytes: freeBytes(), usedBytes: usedBytes() });

/** Le meilleur fichier LISIBLE de ce titre, revérifié sur le disque par le moteur. */
export async function localSourceForItem(itemId: string): Promise<OfflineLocalSource | null> {
  const source = await askOffline({ domain: "offline", type: "localSource", itemId }).catch(() => null);
  if (source === null) return null;
  const subtitleUris = source.subtitleFiles.map((file) => ({ uri: file.absolutePath, fileName: file.fileName }));
  return { ...source, fileUri: source.absolutePath, subtitleUris };
}

/** Progression locale ; l'échéance d'auto-suppression est posée par le moteur. */
export const savePlaybackState = (itemId: string, positionTicks: number, played: boolean, queueForSync: boolean): void =>
  tellOffline({ domain: "offline", type: "savePlaybackState", itemId, positionTicks: Math.round(positionTicks), played, queueForSync });

export const restartLocalPlayback = (itemId: string): void => tellOffline({ domain: "offline", type: "restartPlayback", itemId });

/** Le rond « vu » des fiches locales, pour un titre ou toute une série : le serveur l'apprend au retour. */
export const setLocalWatched = (itemIds: string[], played: boolean): Promise<null> =>
  askOffline({ domain: "offline", type: "setLocalWatched", itemIds, played });

/** Un tour de resynchronisation des lectures ; hors ligne ou refusé, la file attend. */
export const syncPlayback = (scope: OfflineSyncScope, force = false): Promise<OfflineSyncResult> =>
  askOffline({ domain: "offline", type: "syncPlaybackState", scope, force }).catch(() => ({ pushed: 0, pulled: 0 }));

/** Le titre qu'on VIENT de finir part tout de suite si c'était demandé ; les autres échéances, le moteur les tient. */
export function purgeDue(exemptItemId: string): void {
  clearNowPlaying(exemptItemId);
  tellOffline({ domain: "offline", type: "purgeDue", exemptItemId });
}
