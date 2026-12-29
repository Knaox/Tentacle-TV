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

let root: string | null = null;

/** `Documents/offline`, en URI `file://`, sans barre finale. Demandé une fois au système : il ne change pas tant que l'app vit. */
export const offlineRootUri = (): string => (root ??= trimmed(new Directory(Paths.document, OFFLINE_DIR_NAME).uri));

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

/** Une image que le moteur dit être là (`OfflineArt`, `poster`), prête pour `source` ; `null` : aucune. */
export const artUri = (rel: string | null): string | null => (rel === null ? null : resourceUri(rel));

export function readLocalText(uri: string): string | null {
  try {
    return new File(uri).textSync();
  } catch {
    return null;
  }
}

/** L'espace libre de l'appareil, en octets. */
export const freeBytes = (): number => Paths.availableDiskSpace;
