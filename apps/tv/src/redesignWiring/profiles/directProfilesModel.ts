import type { TFunction } from "i18next";
import type { PinEntry } from "@tentacle-tv/core/generated/PinEntry";
import type { WhoCaption } from "@tentacle-tv/core/generated/WhoCaption";
import type { WhoMessage } from "@tentacle-tv/core/generated/WhoMessage";
import type { WhoTile } from "@tentacle-tv/core/generated/WhoTile";
import { FAMILY_PROFILE_COLORS, type FamilyProfileColor } from "@tentacle-tv/shared";
import { PROFILE_COLOR_STOPS } from "../../redesign/screens/profiles/profileColors";
import type { PinPadModel, ProfileTileModel } from "../../redesign/screens/profiles/ProfilesView";
import { greetingKey } from "../../redesign/screens/shared/greeting";
import { formatUnlockTime } from "./profilesModel";

/**
 * Ce que « Qui regarde ? » montre SANS serveur Tentacle : le moteur rend des visages prêts à dessiner et des phrases (une
 * clé, ce qu'elle cite) ; ici, la forme que prend la vue de la TV. Rien ne s'y décide.
 */

/** Une phrase du moteur, à l'heure de l'appareil. */
export function said(words: WhoMessage | WhoCaption, t: TFunction, language: string, now: number): string {
  const time = words.untilMs === null ? "" : formatUnlockTime(new Date(words.untilMs).toISOString(), language, now);
  return t(words.key, { time, count: "count" in words && words.count !== null ? words.count : undefined });
}

/** Le NOM de la couleur dont le moteur donne les deux teintes : la vue de la TV peint par nom. */
export function colorOf(stops: readonly [string, string]): FamilyProfileColor {
  return FAMILY_PROFILE_COLORS.find((color) => PROFILE_COLOR_STOPS[color][0] === stops[0]) ?? "violet";
}

export function directTile(tile: WhoTile, t: TFunction, language: string, now: number): ProfileTileModel {
  const caption = tile.caption ? said(tile.caption, t, language, now) : null;
  return {
    id: tile.id,
    name: tile.name,
    color: colorOf(tile.colorStops),
    avatarUri: tile.portraitUrl ?? undefined,
    hasPin: tile.needsPin,
    guest: tile.kind === "guest",
    lockedLabel: tile.locked ? caption : null,
    // « Invité » a déjà sa place sous le nom.
    note: tile.signedOut ? caption : null,
  };
}

export function directPad(tile: WhoTile, entry: PinEntry, message: WhoMessage | null, t: TFunction, language: string, now: number): PinPadModel {
  return {
    profile: directTile(tile, t, language, now),
    title: t(greetingKey(new Date(now)), { name: tile.name }),
    hint: null,
    typed: entry.digits.length,
    phase: entry.phase,
    message: message ? said(message, t, language, now) : null,
  };
}
