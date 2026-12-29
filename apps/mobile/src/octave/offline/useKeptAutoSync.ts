/**
 * Octave (mobile) — la tenue à jour de la musique gardée est au MOTEUR (`octave.offlineSyncAuto`, la même qu'au bureau) :
 * relevé complet au départ et à chaque retour du réseau, la playlist touchée aux évènements `music:*` du serveur, et c'est lui
 * qui relit, décide et transfère. Ici, seulement ce qu'il ne peut pas savoir : le réglage de l'appareil (allumé d'office), la
 * portée de la musique gardée, et la place libre du téléphone. Redit seulement quand l'un des trois change.
 */
import { useEffect } from "react";
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { MusicOfflineSurface } from "@tentacle-tv/core/generated/octave/MusicOfflineSurface";
import { freeBytes } from "@/offline/engine/deviceFiles";

async function tell(on: boolean, surface: MusicOfflineSurface): Promise<void> {
  const door = await whenCoreDoorSettled();
  if (door) await askCore(door, { domain: "octave", type: "offlineSyncAuto", on, surface, freeBytes: freeBytes() });
}

export function useKeptAutoSync(surface: MusicOfflineSurface, on: boolean): void {
  const active = on && surface.visible;
  // La portée est figée sur ce qu'elle dit (`useMusicOfflineSurface`) : elle ne change que si elle change vraiment.
  useEffect(() => { void tell(active, surface); }, [active, surface]);
}
