import { AVATAR_CHARACTERS, type AvatarCharacter } from "@tentacle-tv/shared";

/**
 * La GALERIE DES AVATARS de la TV (Apple TV, Android TV) — l'écran où l'on
 * choisit sa photo de profil dans la troupe des personnages. Module pur : ce
 * que l'écran décide (sections, clés de focus, entrée, envoi, Retour) ;
 * l'adaptateur l'applique, l'intégration envoie l'image.
 *
 * - La troupe sur des lignes de cinq : d'abord une sélection prise dans les
 *   trois collections, « Plus tard » au bout de la troisième ligne ; atteindre
 *   cette ligne découvre dessous tous les autres (shared `avatarCatalog`).
 * - OK sur un personnage le CHOISIT : son image part comme photo Jellyfin du
 *   sujet (`sending`), puis l'écran confirme un instant (`done`) et se ferme.
 *   Un échec rend la main sur la grille, le personnage marqué (`failedId`).
 * - Un seul envoi à la fois : un OK pendant l'envoi ne fait rien.
 * - Retour vaut « Plus tard » — sauf pendant l'envoi et la confirmation, où il
 *   est retenu : la photo part, l'écran se ferme de lui-même dans l'instant.
 * - L'entrée : le premier personnage, jamais « Plus tard ».
 */

/** Les colonnes de la grille. */
export const AVATAR_GALLERY_COLUMNS = 5;
/** La ligne qui se termine par « Plus tard » : elle a un personnage de moins. */
export const AVATAR_GALLERY_LATER_ROW = 2;

/** Ceux qu'on voit d'emblée, dans l'ordre. */
const FIRST: readonly string[] = [
  "mistigri", "huit", "bulle", "licorne", "plaid",
  "minuit", "goupil", "bambou", "paillette", "bip",
  "flocon", "pleinelune", "orbite", "frankie",
];

/** La troupe entière, ligne par ligne. */
export function avatarGalleryRows(): AvatarCharacter[][] {
  const first = FIRST.flatMap((id) => AVATAR_CHARACTERS.filter((character) => character.id === id));
  const troupe = [...first, ...AVATAR_CHARACTERS.filter((character) => !FIRST.includes(character.id))];
  const rows: AvatarCharacter[][] = [];
  for (let at = 0; at < troupe.length; ) {
    const size = AVATAR_GALLERY_COLUMNS - (rows.length === AVATAR_GALLERY_LATER_ROW ? 1 : 0);
    rows.push(troupe.slice(at, at + size));
    at += size;
  }
  return rows;
}

/**
 * Combien de lignes la page montre. Elle s'ouvre sur trois ; le focus arrivé sur
 * la troisième (`reached`, la plus basse ligne atteinte), la suite paraît
 * dessous, et reste. BAS y mène alors comme d'une ligne à l'autre.
 */
export function avatarRowsShown(reached: number, count: number): number {
  return reached >= AVATAR_GALLERY_LATER_ROW ? count : Math.min(count, AVATAR_GALLERY_LATER_ROW + 1);
}

/** Une ligne de la grille : une section de voisinage. */
export const avatarRowKey = (row: number): string => `avatarGallery:row:${row}`;

const TILE_PREFIX = "avatarGallery:tile:";

/** La clé d'un personnage de la grille. */
export const avatarTileKey = (id: string): string => `${TILE_PREFIX}${id}`;

/** Le personnage d'une clé de la grille ; null hors de la grille. */
export function avatarIdOfKey(focusKey: string): string | null {
  return focusKey.startsWith(TILE_PREFIX) ? focusKey.slice(TILE_PREFIX.length) || null : null;
}

/** « Plus tard », au bout de la troisième ligne. */
export const AVATAR_GALLERY_LATER_KEY = "avatarGallery:later";

/** Le focus d'entrée : le premier personnage — jamais « Plus tard ». */
export function avatarGalleryEntryKey(rows: readonly (readonly AvatarCharacter[])[]): string {
  const first = rows[0]?.[0];
  return first ? avatarTileKey(first.id) : AVATAR_GALLERY_LATER_KEY;
}

/** Ce qui ne vaut qu'un OK commencé dessus : la galerie paraît sous l'OK qui l'a ouverte. */
export function avatarGalleryGuardedKeys(rows: readonly (readonly AvatarCharacter[])[]): string[] {
  return [...rows.flat().map((character) => avatarTileKey(character.id)), AVATAR_GALLERY_LATER_KEY];
}

/** L'état de l'écran : on parcourt (après un échec éventuel), on envoie, c'est fait. */
export type AvatarGalleryPhase =
  | { kind: "browsing"; failedId: string | null }
  | { kind: "sending"; id: string }
  | { kind: "done"; id: string };

export const AVATAR_GALLERY_START: AvatarGalleryPhase = { kind: "browsing", failedId: null };

/** Le temps de la confirmation (« C'est fait ») avant que l'écran se ferme. */
export const AVATAR_GALLERY_DONE_MS = 900;

/** Un envoi part, ou un écran déjà occupé ignore l'OK. */
export function avatarGalleryBusy(phase: AvatarGalleryPhase): boolean {
  return phase.kind !== "browsing";
}

/** OK sur un personnage : l'envoi part — sauf si un autre est en cours ou fait. */
export function pickAvatar(phase: AvatarGalleryPhase, id: string): AvatarGalleryPhase {
  return avatarGalleryBusy(phase) ? phase : { kind: "sending", id };
}

/** L'envoi a répondu : c'est fait, ou la grille rend la main, le personnage marqué. */
export function avatarPickSettled(phase: AvatarGalleryPhase, sent: boolean): AvatarGalleryPhase {
  if (phase.kind !== "sending") return phase;
  return sent ? { kind: "done", id: phase.id } : { kind: "browsing", failedId: phase.id };
}

export type AvatarGalleryBackAction = "skip" | "hold";

/** Retour : « Plus tard » ; retenu pendant l'envoi et la confirmation. */
export function avatarGalleryBackAction(phase: AvatarGalleryPhase): AvatarGalleryBackAction {
  return avatarGalleryBusy(phase) ? "hold" : "skip";
}

/**
 * À qui la galerie donne une photo — le pendant de `useAvatarTarget` du web :
 * - `self` : le sujet de la session (profil ouvert, ou compte jumelé) — sa
 *   photo Jellyfin, posée par le proxy (`avatars.devicePhoto`) ;
 * - `guest` : un invité de la Famille, que le SERVEUR habille
 *   (`family.guestPhotos`) — la règle de qui peut l'habiller depuis une TV
 *   est celle du serveur.
 */
export type AvatarGalleryTarget =
  | { kind: "self" }
  | { kind: "guest"; userId: string; name: string };

export const SELF_AVATAR_TARGET: AvatarGalleryTarget = { kind: "self" };
