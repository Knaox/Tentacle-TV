/**
 * Octave — OÙ entre un titre ajouté à une playlist (lot fl, 30/10, Damien : « en affichage personnalisé, un titre
 * que j'ajoute doit s'afficher en haut »). Pur.
 *
 * Serveur qui le sait (`music.addOnTop`, 1.41.0 : il date l'ajout aussitôt, « Derniers ajouts » reste juste) : EN
 * TÊTE de la playlist — l'ordre personnalisé d'une playlist à soi EST l'ordre de Jellyfin, et un titre que l'ordre
 * gardé ne connaît pas, sans prédécesseur, se pose en tête (`applyCustomOrder`). Une playlist PARTAGÉE aussi depuis
 * le 12/12 (Damien : un ajout y allait en bas) : le titre posé en tête de Jellyfin entre en tête de l'ordre de
 * chacun (`newcomers` = `end`). Serveur d'avant : il ignore la place pour une partagée, la fin, comme avant.
 */

import type { isSharedPlaylist } from "../../music/musicPlaylistMembers";

/** Une playlist telle que les clients la tiennent (ses droits, son partage) ; seul son réglage compte ici. */
type PlaylistRights = Parameters<typeof isSharedPlaylist>[0] & { newTracks?: "top" | "bottom" };

/**
 * La place d'un ajout : `0` (en tête), sinon `end` (absente : la fin). Une playlist réglée « nouveaux titres en bas »
 * (`music.newTracksPlace`, vague 4L) : la fin — le serveur l'applique aussi, à tout ajout.
 */
export function addPlace<T extends number | undefined>(playlist: PlaylistRights, onTop: boolean, end: T): number | T {
  return onTop && playlist.newTracks !== "bottom" ? 0 : end;
}
