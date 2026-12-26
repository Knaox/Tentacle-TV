/**
 * Les fichiers des titres gardés, vus du mobile : la racine `Documents/offline/` et ce que l'app y lit
 * elle-même (photos, fiches). Le moteur tient tout le reste — la base, les médias, ce qui s'efface.
 *
 * Les chemins sont des URI `file://` : ce que le lecteur vidéo et `expo-image` prennent tels quels, et ce
 * que le moteur sait lire. La racine se recalcule à chaque lancement : le conteneur d'iOS change de
 * chemin à chaque mise à jour, et la base ne garde que des chemins relatifs.
 */
import { Directory, File, Paths } from "expo-file-system";
import { setExcludedFromBackup } from "../../../modules/offline-storage";

export const OFFLINE_DIR_NAME = "offline";

const trimmed = (uri: string): string => uri.replace(/\/+$/, "");

/** `Documents/offline`, en URI `file://`, sans barre finale. */
export const offlineRootUri = (): string => trimmed(new Directory(Paths.document, OFFLINE_DIR_NAME).uri);

/** Crée la racine et l'écarte de la sauvegarde du système. Rend son URI. */
export function prepareOfflineRoot(): string {
  const root = offlineRootUri();
  new Directory(root).create({ intermediates: true, idempotent: true });
  setExcludedFromBackup(root, true);
  return root;
}

/** Un chemin relatif de la base (`media/<id>/…`, `meta/<id>/…`) ; hors de ces deux dossiers, il est refusé. */
export function resourceUri(rel: string): string {
  const parts = rel.split("/");
  const plain = parts.every((part) => part !== "" && part !== "." && part !== ".." && !/[%:\\]/.test(part));
  if (!plain || (parts[0] !== "media" && parts[0] !== "meta")) throw new Error("invalid-path");
  return `${offlineRootUri()}/${rel}`;
}

/** L'URI d'une pièce de la photo d'un titre (`item.json`, `primary.jpg`, `segments.json`…). */
export const metaUri = (itemId: string, fileName: string): string => resourceUri(`meta/${itemId}/${fileName}`);

export function localExists(uri: string): boolean {
  try {
    return Paths.info(uri).exists;
  } catch {
    return false;
  }
}

/** La taille d'un fichier, `null` s'il n'est pas là. */
export function localSize(uri: string): number | null {
  try {
    const file = new File(uri);
    return file.exists ? file.size : null;
  } catch {
    return null;
  }
}

export function removeLocal(uri: string): void {
  try {
    const file = new File(uri);
    if (file.exists) file.delete();
  } catch {
    // Un `.part` qui reste sera jeté au prochain passage du moteur.
  }
}

export function readLocalText(uri: string): string | null {
  try {
    return new File(uri).textSync();
  } catch {
    return null;
  }
}

export function readLocalJson<T>(uri: string): T | null {
  const text = readLocalText(uri);
  if (text === null) return null;
  try {
    return JSON.parse(text) as T;
  } catch {
    return null;
  }
}

/** L'espace libre de l'appareil, en octets. */
export const freeBytes = (): number => Paths.availableDiskSpace;
