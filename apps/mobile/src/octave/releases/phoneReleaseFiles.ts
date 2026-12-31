/**
 * Octave mobile — les fichiers audio du TÉLÉPHONE (le ZIP d'un achat, l'image de pochette jointe) pour l'import d'une sortie : le
 * sélecteur du système (iOS : Fichiers ; Android : le sélecteur de documents), plusieurs fichiers d'un coup, COPIÉS dans le cache
 * de l'app : une adresse `file://` que le moteur relit par tranches, même après une coupure. Rien n'en passe par le JavaScript.
 */

import * as DocumentPicker from "expo-document-picker";
import { Directory, File, Paths } from "expo-file-system";
import { copyAsync } from "expo-file-system/legacy";
import type { OctaveReleaseFile } from "@tentacle-tv/core/generated/octave/OctaveReleaseFile";
import type { OctaveReleaseLot } from "@tentacle-tv/core/generated/octave/OctaveReleaseLot";
import type { SharedAudioFile } from "@tentacle-tv/shared/octave/mode";
import { sortFiles } from "./useReleases";

/** Ce que le sélecteur propose : l'audio, les archives, les images de pochette. Le tri est au moteur. */
const PROPOSED = ["audio/*", "application/zip", "application/x-zip-compressed", "application/x-zip", "image/jpeg", "image/png", "image/webp"];

/** Le sélecteur du système ; `null` : rien choisi (annulé). */
export async function pickPhoneAudio(): Promise<OctaveReleaseLot | null> {
  const result = await DocumentPicker.getDocumentAsync({ type: PROPOSED, multiple: true, copyToCacheDirectory: true });
  if (result.canceled || !result.assets?.length) return null;
  return sortFiles(result.assets.map((asset) => ({
    uri: asset.uri, name: asset.name, size: asset.size ?? new File(asset.uri).size, type: asset.mimeType ?? "",
  })));
}

/** Le dossier du cache où arrivent les fichiers PARTAGÉS (vidé par le système au besoin, jamais par nous en cours). */
const SHARED_DIR = "octave-shared";

/**
 * Des fichiers partagés vers l'app (Android : `content://`, lisibles tant que l'activité vit ; iOS : `file://` de
 * la boîte de réception) COPIÉS dans le cache de l'app : une adresse `file://` qui se relit par tranches, même pour
 * une reprise plus tard. Un fichier illisible est laissé de côté.
 */
export async function adoptSharedFiles(shared: readonly SharedAudioFile[]): Promise<OctaveReleaseFile[]> {
  const dir = new Directory(Paths.cache, SHARED_DIR);
  if (!dir.exists) dir.create({ intermediates: true });
  const out: OctaveReleaseFile[] = [];
  for (const [i, item] of shared.entries()) {
    try {
      const safe = item.name.replace(/[\\/:*?"<>|]/g, "_").slice(0, 120) || "audio";
      const target = new File(dir, `${Date.now()}-${i}-${safe}`);
      await copyAsync({ from: item.uri, to: target.uri });
      out.push({ uri: target.uri, name: item.name, size: target.size, type: item.type });
    } catch {
      // Le droit de lecture expiré, un fichier disparu : on passe au suivant.
    }
  }
  return out;
}
