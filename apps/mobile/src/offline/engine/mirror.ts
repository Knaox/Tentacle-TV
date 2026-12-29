/**
 * Ce que le moteur tient, reflété pour les lectures SYNCHRONES de l'app : la liste des titres gardés, l'état
 * du moteur, les réglages de ses transferts.
 *
 * Rien n'est décidé ici. Le moteur annonce un changement, on relit, PUIS on prévient les écrans : ils
 * trouvent toujours la liste d'aujourd'hui.
 */
import type { OfflineEngineStatus } from "@tentacle-tv/core/generated/OfflineEngineStatus";
import type { OfflineListEntry } from "@tentacle-tv/core/generated/OfflineListEntry";
import type { OfflineOnDevice } from "@tentacle-tv/core/generated/OfflineOnDevice";
import type { OfflineSurfaceView } from "@tentacle-tv/core/generated/OfflineSurfaceView";
import type { OfflineTransferSettings } from "@tentacle-tv/core/generated/OfflineTransferSettings";
import { askOffline } from "./askOffline";

interface Mirror {
  entries: OfflineListEntry[];
  status: OfflineEngineStatus | null;
  usedBytes: number;
  transfers: OfflineTransferSettings | null;
  surface: OfflineSurfaceView;
  onDevice: OnDevice;
}

/** « Ce titre est-il déjà ici ? », lu par chaque carte : d'un coup, sans parcourir une liste. */
export interface OnDevice {
  items: ReadonlyMap<string, OfflineOnDevice["items"][number]["state"]>;
  groups: ReadonlyMap<string, OfflineOnDevice["groups"][number]>;
}

const NOTHING_SEEN: OfflineSurfaceView = { visible: false, canKeep: false, canLight: false, keepRight: "unknown", expired: false, ready: 0, active: 0 };
const EMPTY: Mirror = { entries: [], status: null, usedBytes: 0, transfers: null, surface: NOTHING_SEEN, onDevice: { items: new Map(), groups: new Map() } };

let mirror: Mirror = EMPTY;
let known: Promise<void> | null = null;
let again = false;

/** Relit tout. Demandée pendant une relecture, elle en refait une derrière : la dernière a toujours raison. */
export function refreshMirror(): Promise<void> {
  if (known !== null) {
    again = true;
    return known;
  }
  const read = async (): Promise<void> => {
    do {
      again = false;
      try {
        const [entries, status, usedBytes, transfers, surface, here] = await Promise.all([
          askOffline({ domain: "offline", type: "list" }),
          askOffline({ domain: "offline", type: "engineStatus" }),
          askOffline({ domain: "offline", type: "diskUsage" }),
          askOffline({ domain: "offline", type: "transferSettings" }),
          askOffline({ domain: "offline", type: "surface" }),
          askOffline({ domain: "offline", type: "onDevice" }),
        ]);
        showTransfers(transfers);
        mirror = {
          entries, status, usedBytes, transfers, surface,
          onDevice: { items: new Map(here.items.map((item) => [item.itemId, item.state])), groups: new Map(here.groups.map((group) => [group.id, group])) },
        };
      } catch {
        // Personne n'est connecté, ou la base ne répond pas : rien à montrer.
        mirror = EMPTY;
      }
    } while (again);
  };
  known = read().finally(() => {
    known = null;
  });
  return known;
}

/** Les titres gardés, si c'est bien CE compte qui les garde ; un profil n'en voit rien. */
export const entriesOf = (userId: string): OfflineListEntry[] => (mirror.status?.account === userId ? mirror.entries : []);

export const engineStatus = (): OfflineEngineStatus | null => mirror.status;
export const usedBytes = (): number => mirror.usedBytes;
export const transferSettings = (): OfflineTransferSettings | null => mirror.transfers;
export const offlineSurface = (): OfflineSurfaceView => mirror.surface;
export const onDevice = (): OnDevice => mirror.onDevice;

const transfersListeners = new Set<() => void>();

function showTransfers(next: OfflineTransferSettings | null): void {
  const before = mirror.transfers;
  mirror = { ...mirror, transfers: next };
  if (before?.wifiOnly === next?.wifiOnly && before?.background === next?.background) return;
  for (const listener of [...transfersListeners]) listener();
}

/** Les réglages des transferts ont changé, ou viennent d'être lus. */
export function onTransfersChanged(listener: () => void): () => void {
  transfersListeners.add(listener);
  return () => void transfersListeners.delete(listener);
}

/** Ce que la base dit d'une installation neuve, en attendant qu'elle parle. */
const UNTOUCHED: OfflineTransferSettings = { wifiOnly: true, background: true, cellularAccepted: false, waits: null };

/** Un réglage touché : montré tout de suite, puis tel que le moteur le rend. */
export function changeTransfers(change: { wifiOnly?: boolean; background?: boolean }): void {
  showTransfers({ ...(mirror.transfers ?? UNTOUCHED), ...change });
  void askOffline({ domain: "offline", type: "setTransferSettings", ...change }).then(showTransfers, () => undefined);
}
