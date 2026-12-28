/**
 * La façade de la MUSIQUE gardée (Octave) vers le moteur : même base, même file, mêmes relances, même
 * contrôle d'espace que les films. Le chemin de chaque média est revalidé par lui (un chemin du serveur
 * Tentacle, jamais une autre origine), et la pochette vient avec le titre.
 */
import { askOrRefuse } from "@tentacle-tv/api-client";
import type { KeepCollection } from "@tentacle-tv/core/generated/octave/KeepCollection";
import type { MusicOfflineSurface } from "@tentacle-tv/core/generated/octave/MusicOfflineSurface";
import type { OfflineKeepTold } from "@tentacle-tv/core/generated/octave/OfflineKeepTold";
import type { KeptMusicCollection, KeptMusicTrack } from "@tentacle-tv/offline-core";
import type { CollectionInput } from "@tentacle-tv/offline-core/music";
import { clearProgress } from "@tentacle-tv/offline-core/react";
import { askOffline } from "@/offline/engine/askOffline";
import { freeBytes, resourceUri } from "@/offline/engine/deviceFiles";
import { whenOfflineReady } from "@/offline/engineRuntime";
import type { MusicTrack } from "@tentacle-tv/shared/music";

/** Rien d'appris d'avance : ce que la file du lecteur ajouterait à cette question. */
const NO_QUEUE = { uidSeq: 0, reviveSeq: 0, kept: [] };

/**
 * « Garder hors ligne » : le moteur écarte ce que ce compte ne peut pas garder, demande au serveur sous quelle forme prendre le
 * reste, met en file, et refuse en bloc faute de place. `silent` : les titres connus pour ne se lire nulle part, jamais tentés.
 */
export async function keepMusic(
  tracks: readonly MusicTrack[], collection: KeepCollection | null, surface: MusicOfflineSurface, silent: readonly string[],
): Promise<OfflineKeepTold> {
  await whenOfflineReady();
  return askOrRefuse({
    domain: "octave", type: "offlineKeep", surface, freeBytes: freeBytes(),
    tracks: tracks as unknown as Record<string, unknown>[],
    ...(collection ? { collection: { ...collection, trackKeys: [...collection.trackKeys] } } : {}),
    env: { ...NO_QUEUE, learned: silent.map((key) => ({ key, playable: "no" })) },
  });
}

/** Ce que le compte de l'appareil a gardé : les titres et ce qui les retient. Pendant un profil : rien. */
export async function listKeptMusic(): Promise<{ tracks: KeptMusicTrack[]; collections: KeptMusicCollection[] }> {
  const kept = await askOffline({ domain: "offline", type: "musicList" });
  return { tracks: kept.tracks as KeptMusicTrack[], collections: kept.collections as KeptMusicCollection[] };
}

/** Retire ces fichiers (et la collection) ; un fichier partagé avec un autre compte reste à lui. */
export async function removeKeptMusic(fileIds: readonly number[], collectionKey: string | null): Promise<void> {
  await askOffline({ domain: "offline", type: "musicRemove", fileIds: [...fileIds], collectionKey });
  for (const fileId of fileIds) clearProgress(fileId);
}

/** La tenue à jour réécrit des collections (titres ajoutés, retirés, remplacés) et en efface (une retenue levée). */
export async function saveKeptMusicCollections(save: readonly CollectionInput[], remove: readonly string[]): Promise<void> {
  await askOffline({ domain: "offline", type: "musicSaveCollections", save: [...save], remove: [...remove] });
}

/** L'URI d'une ressource gardée à côté d'un titre (sa pochette, `coverRel`) ; `null` si le chemin ne tient pas. */
export function keptMusicResourceUri(rel: string): string | null {
  try {
    return resourceUri(rel);
  } catch {
    return null;
  }
}
