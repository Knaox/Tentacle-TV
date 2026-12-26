/**
 * La façade de la MUSIQUE gardée (Octave) vers le moteur : même base, même file, mêmes relances, même
 * contrôle d'espace que les films. Le chemin de chaque média est revalidé par lui (un chemin du serveur
 * Tentacle, jamais une autre origine), et la pochette vient avec le titre.
 */
import type { OfflineMusicKeepItem } from "@tentacle-tv/core/generated/OfflineMusicKeepItem";
import type { OfflineMusicTrack } from "@tentacle-tv/core/generated/OfflineMusicTrack";
import type { KeptMusicCollection, KeptMusicTrack, MusicKeepItem } from "@tentacle-tv/offline-core";
import type { CollectionInput } from "@tentacle-tv/offline-core/music";
import { clearProgress } from "@tentacle-tv/offline-core/react";
import { askOffline } from "@/offline/engine/askOffline";
import { freeBytes, localSize, resourceUri } from "@/offline/engine/deviceFiles";

/** Un titre gardé, et où est son fichier. */
export type KeptTrackOnDevice = KeptMusicTrack & Pick<OfflineMusicTrack, "relPath">;

/** Met le lot en file — ou le refuse en bloc faute de place — avec ce qui le retient. */
export async function keepMusicOffline(items: readonly MusicKeepItem[], collection: CollectionInput | null): Promise<{ accepted: boolean; neededBytes: number }> {
  const lot = items as readonly MusicKeepItem[] as OfflineMusicKeepItem[];
  const outcome = await askOffline({ domain: "offline", type: "musicEnqueue", items: lot, freeBytes: freeBytes(), collection });
  return { accepted: outcome.accepted, neededBytes: outcome.neededBytes };
}

/** Ce que le compte de l'appareil a gardé : les titres et ce qui les retient. Pendant un profil : rien. */
export async function listKeptMusic(): Promise<{ tracks: KeptTrackOnDevice[]; collections: KeptMusicCollection[] }> {
  const kept = await askOffline({ domain: "offline", type: "musicList" });
  return { tracks: kept.tracks as KeptTrackOnDevice[], collections: kept.collections as KeptMusicCollection[] };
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

/**
 * L'URI `file://` de cette copie, revérifiée sur le disque (présente ; un original, à sa taille exacte) ; `null` :
 * le serveur, comme si rien n'était gardé. Sans question au moteur : le lecteur la demande au moment de lire.
 */
export function keptMusicFileUri(kept: KeptMusicTrack): string | null {
  const { relPath } = kept as Partial<KeptTrackOnDevice>;
  const uri = relPath ? keptMusicResourceUri(relPath) : null;
  const size = uri === null ? null : localSize(uri);
  if (size === null) return null;
  const announced = kept.variant === "original" ? (kept.expectedSize ?? 0) : 0;
  return announced > 0 && size !== announced ? null : uri;
}

/** L'URI d'une ressource gardée à côté d'un titre (sa pochette, `coverRel`) ; `null` si le chemin ne tient pas. */
export function keptMusicResourceUri(rel: string): string | null {
  try {
    return resourceUri(rel);
  } catch {
    return null;
  }
}
