/**
 * Ce que le moteur tient, reflété pour les lectures SYNCHRONES de l'app : la liste des titres gardés, l'état
 * du moteur, les réglages de sa base (« Wi-Fi seulement », jetons de reprise, caches de langues).
 *
 * Rien n'est décidé ici. Le moteur annonce un changement, on relit, PUIS on prévient les écrans : ils
 * trouvent toujours la liste d'aujourd'hui.
 */
import type { OfflineEngineStatus } from "@tentacle-tv/core/generated/OfflineEngineStatus";
import type { OfflineListEntry } from "@tentacle-tv/core/generated/OfflineListEntry";
import { askOffline, tellOffline } from "./askOffline";

interface Mirror {
  entries: OfflineListEntry[];
  status: OfflineEngineStatus | null;
  usedBytes: number;
}

const EMPTY: Mirror = { entries: [], status: null, usedBytes: 0 };

let mirror: Mirror = EMPTY;
let settings = new Map<string, string>();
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
        const [entries, status, usedBytes] = await Promise.all([
          askOffline({ domain: "offline", type: "list" }),
          askOffline({ domain: "offline", type: "engineStatus" }),
          askOffline({ domain: "offline", type: "diskUsage" }),
        ]);
        mirror = { entries, status, usedBytes };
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

const settingsListeners = new Set<() => void>();

/**
 * Les réglages de la base viennent d'être lus. Annoncé ici et non par `engineRuntime` : `settings.ts` s'y abonne dès son
 * chargement, et `engineRuntime` l'importe (par `backgroundTransfers`) — la boucle empêchait l'app de démarrer.
 */
export function onOfflineSettingsLoaded(listener: () => void): () => void {
  settingsListeners.add(listener);
  return () => void settingsListeners.delete(listener);
}

/** Une fois la base ouverte : ses réglages, d'un coup. */
export async function loadSettings(): Promise<void> {
  const all = await askOffline({ domain: "offline", type: "settingsAll" });
  settings = new Map(Object.entries(all).flatMap(([key, value]) => (value === undefined ? [] : [[key, value] as const])));
  for (const listener of [...settingsListeners]) listener();
}

export const settingOf = (key: string): string | null => settings.get(key) ?? null;

export function writeSetting(key: string, value: string): void {
  settings.set(key, value);
  tellOffline({ domain: "offline", type: "settingSet", key, value });
}

export function removeSetting(key: string): void {
  if (!settings.delete(key)) return;
  tellOffline({ domain: "offline", type: "settingRemove", key });
}
