/**
 * « Sur cet appareil », lu par une carte, une ligne d'épisode, une feuille : dans le reflet du moteur, une valeur par
 * appelant. Un titre qui change d'état ne redessine que ses cartes.
 */
import { useCallback, useMemo, useSyncExternalStore } from "react";
import type { DeviceItemState } from "@tentacle-tv/core/generated/DeviceItemState";
import type { CardDeviceState, MediaItem } from "@tentacle-tv/shared";
import { onDevice, type OnDevice } from "@/offline/engine/mirror";
import { subscribeOfflineChanged } from "@/offline/engineRuntime";

function useHere<T>(pick: (here: OnDevice) => T): T {
  const read = () => pick(onDevice());
  return useSyncExternalStore(subscribeOfflineChanged, read, read);
}

/** L'état d'un film ou d'un épisode : prêt, en route, en échec, ou absent. */
export const useDeviceItemState = (itemId: string | undefined): DeviceItemState | null => useHere(({ items }) => (itemId ? (items.get(itemId) ?? null) : null));

/** Pour une LIGNE : prêt, en route, ou rien ; un échec se rattrape par un nouveau « garder ». */
export function useEpisodeOfflineState(itemId: string | undefined): "complete" | "active" | null {
  const state = useDeviceItemState(itemId);
  return state === "error" ? null : state;
}

/** Ce que l'appareil garde d'une série ou d'une saison : ses épisodes prêts, ceux qui arrivent. */
export function useDeviceGroupState(groupId: string | undefined): { kept: number; active: number } {
  const kept = useHere(({ groups }) => (groupId ? (groups.get(groupId)?.kept ?? 0) : 0));
  const active = useHere(({ groups }) => (groupId ? (groups.get(groupId)?.active ?? 0) : 0));
  return useMemo(() => ({ kept, active }), [kept, active]);
}

/** Ce qu'une carte dit de l'appareil : le titre entier, des épisodes, ou rien. */
export function useCardDeviceState({ Id, Type }: Pick<MediaItem, "Id" | "Type">): CardDeviceState | null {
  const pick = useCallback(({ items, groups }: OnDevice): CardDeviceState | null => {
    if (Type === "Series" || Type === "Season") return (groups.get(Id)?.kept ?? 0) > 0 ? "some" : null;
    return (Type === "Movie" || Type === "Episode") && items.get(Id) === "complete" ? "all" : null;
  }, [Id, Type]);
  return useHere(pick);
}
