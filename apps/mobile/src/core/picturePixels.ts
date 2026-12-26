/**
 * Les pixels d'une image du réseau, prêtés au moteur : le thème d'une page (`engineLooks`), le rangement par couleur.
 *
 * LA PREMIÈRE PASSE SEULE. `expo-image` ne crée son chargeur qu'à la première image demandée, et cette naissance ne
 * supporte pas deux fils à la fois : quatre images demandées ensemble au démarrage arrêtaient l'app.
 */
import { Image } from "expo-image";
import { readPixels } from "@tentacle-tv/core-native";

let born: Promise<unknown> | null = null;

/** `side` : assez pour lire 64 × 64 pixels, sans décoder une affiche entière. `out` : le carré rendu, quand 64 ne suffit pas. */
export async function picturePixels(url: string, side: number, out?: number): Promise<string> {
  const load = () => Image.loadAsync({ uri: url }, { maxWidth: side, maxHeight: side });
  if (born === null) {
    const first = load();
    // Manquée ou réussie, le chargeur existe.
    born = first.catch(() => undefined);
    return readPixels(await first, out);
  }
  await born;
  return readPixels(await load(), out);
}
