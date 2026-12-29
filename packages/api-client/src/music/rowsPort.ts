/**
 * Octave — QUI REND LES LISTES de musique : le serveur, demandé d'ici (le web, la TV), ou le MOTEUR de l'application quand elle
 * l'a (le mobile). Le moteur rend la même forme, ses rangées prêtes à dessiner en plus (`core/…/octave/rows`) : lisibles ou non,
 * leur pochette, et ce que la bibliothèque a déjà parmi ce qui vient d'ailleurs. Rien de tout cela ne se recalcule alors ici.
 *
 * TRANSITION : ces crochets sortent du mobile page après page ; chacune demandera ses rangées au moteur elle-même.
 */
import type { MusicCall } from "@tentacle-tv/core/generated/octave/MusicCall";
import type { OctaveExtensionCall } from "@tentacle-tv/core/generated/octave/OctaveExtensionCall";

export interface MusicRowsPort {
  /** Une liste de la bibliothèque ; lève comme un appel au serveur (`TentacleApiError`, ou une panne de réseau). */
  music<T>(call: MusicCall): Promise<T>;
  /** Une liste de l'extension de musique ; `null` : elle n'en sert pas. */
  extension<T>(call: OctaveExtensionCall): Promise<T | null>;
}

let port: MusicRowsPort | null = null;

export function giveMusicRowsToEngine(given: MusicRowsPort | null): void {
  port = given;
}

/** Le moteur rend-il les listes ? Alors il a déjà dit ce que la bibliothèque possède : rien à lui redemander. */
export const musicRowsPort = (): MusicRowsPort | null => port;

/** Par le moteur s'il est là, sinon par le serveur. */
export const musicRows = <T>(call: MusicCall, fetched: () => Promise<T>): Promise<T> => (port ? port.music<T>(call) : fetched());

/** Ce que le moteur pose sur une rangée pour l'écran (`rows::DRESSED`) : rien de tel ne part au serveur ni ne se garde. */
const DRESSED = ["playability", "artwork", "covers", "owned", "ownership", "libraryAlbumId"];

export function undressed<T extends object>(item: T): T {
  return DRESSED.some((name) => name in item) ? (Object.fromEntries(Object.entries(item).filter(([name]) => !DRESSED.includes(name))) as T) : item;
}
