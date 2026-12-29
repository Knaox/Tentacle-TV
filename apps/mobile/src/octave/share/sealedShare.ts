/**
 * Octave (mobile) — ce qu'on PARTAGE vers l'app arrive entier.
 *
 * Le système remet `tentacle://octave/import?shared=<texte>` (ou `file=<adresse>`), et expo-router en décode les valeurs plusieurs
 * fois, sans les réencoder entre-temps. Un « & » coupait donc le texte en deux : un titre de « Simon & Garfunkel » venu de Shazam
 * perdait son lien, et la bibliothèque s'ouvrait à la place. Un fichier de l'app Fichiers (`content://…/primary%3AMusic%2F…`) perdait
 * l'adresse exacte que le système avait permis de lire.
 * Chaque valeur voyage donc SCELLÉE, sans aucun signe qu'un décodage changerait ; la page d'arrivée la rouvre.
 */

const IMPORT = /^((?:tentacle:\/\/|\/)?octave\/import\?)([^#]*)/;
const SEAL = "~~";

/** Lettres, chiffres et signes neutres seulement : « ~ » tient la place de « % ». */
export function seal(value: string): string {
  return SEAL + encodeURIComponent(value).replace(/~/g, "%7E").replace(/%/g, "~");
}

/** La valeur d'un paramètre, scellée ou non (une adresse venue de l'intérieur de l'app ne l'est pas). */
export function unseal<T extends string | string[] | undefined>(value: T): T {
  if (Array.isArray(value)) return value.map((one: string) => unseal(one)) as T;
  if (!value?.startsWith(SEAL)) return value;
  try {
    return decodeURIComponent(value.slice(SEAL.length).replace(/~/g, "%")) as T;
  } catch {
    return value;
  }
}

/** L'adresse d'import que le système remet, chaque valeur scellée ; toute autre adresse, telle quelle. */
export function sealImportPath(path: string): string {
  const found = IMPORT.exec(path);
  if (!found) return path;
  const sealed = found[2]!.split("&").filter(Boolean).map((pair) => {
    const at = pair.indexOf("=");
    if (at < 0) return pair;
    const raw = pair.slice(at + 1);
    let value = raw;
    try { value = decodeURIComponent(raw); } catch { /* Un « % » nu : la valeur est déjà lisible. */ }
    return `${pair.slice(0, at)}=${seal(value)}`;
  });
  return found[1]! + sealed.join("&");
}
