import type { TFunction } from "i18next";
import { familyErrorKey, pickerShowsPinLock, type TvProfileDto } from "@tentacle-tv/shared";
import { isProfileLocked, type PinEntry, type ProfileRefusal } from "@tentacle-tv/tv-core";
import type { ProfileTileModel } from "../../redesign/screens/profiles/ProfilesView";

/**
 * Ce que « Qui regarde ? » montre d'un profil et d'un refus, résolu pour la
 * vue : portrait, blocage et son heure, messages du pavé.
 */

/**
 * Le portrait Jellyfin d'un profil, par le proxy du serveur — il se lit sans
 * jeton. UNE seule adresse par portrait, quelle que soit sa taille à l'écran :
 * « Qui regarde ? », la gestion, le pavé et le rail relisent la même image du
 * cache (une taille par écran refaisait une lecture réseau à chaque écran, et
 * un échec passager laissait l'initiale à la place de la photo).
 */
export function profileAvatarUri(serverUrl: string | null, userId: string, imageTag: string | null): string | undefined {
  if (!serverUrl || !imageTag) return undefined;
  const base = serverUrl.replace(/\/+$/, "");
  return `${base}/api/jellyfin/Users/${encodeURIComponent(userId)}/Images/Primary?tag=${encodeURIComponent(imageTag)}&maxWidth=${AVATAR_SOURCE_PX}&quality=90`;
}

/** La largeur demandée pour tout portrait : la hauteur de l'écran, que « Qui regarde ? » et le pavé lui font couvrir
 *  (Jellyfin n'agrandit jamais : une petite photo reste à sa taille). */
const AVATAR_SOURCE_PX = 1080;

/** L'heure de fin d'un blocage : l'heure seule le jour même, le jour en plus au-delà. */
export function formatUnlockTime(iso: string, language: string, now: number): string {
  const at = new Date(iso);
  if (Number.isNaN(at.getTime())) return "—";
  const time = at.toLocaleTimeString(language, { hour: "2-digit", minute: "2-digit" });
  if (new Date(now).toDateString() === at.toDateString()) return time;
  return `${at.toLocaleDateString(language, { weekday: "long" })} ${time}`;
}

/** `opensWithoutPin` : les profils que l'écran ouvre sans PIN — le profil retenu de cette TV (`planProfilePick`),
 *  celui qu'on vient de quitter par « Changer de profil » (`resumesHeldSession`) —, donc sans cadenas. */
export function tileModelOf(
  profile: TvProfileDto,
  serverUrl: string | null,
  now: number,
  language: string,
  t: TFunction,
  opensWithoutPin: readonly (string | null)[] = [],
): ProfileTileModel {
  const locked = isProfileLocked(profile, now) && profile.lockedUntil;
  return {
    id: profile.userId,
    name: profile.name,
    color: profile.color,
    avatarUri: profileAvatarUri(serverUrl, profile.userId, profile.imageTag),
    hasPin: pickerShowsPinLock(profile, opensWithoutPin),
    guest: profile.kind === "guest",
    lockedLabel: locked ? t("familyTv:lockedUntil", { time: formatUnlockTime(locked, language, now) }) : null,
  };
}

/** La ligne du pavé : un code faux et ses essais restants, ou le blocage et son heure. */
export function pinMessageOf(entry: PinEntry, language: string, now: number, t: TFunction): string | null {
  if (entry.phase === "wrong") return t("familyTv:pin.wrong", { count: entry.attemptsLeft ?? 0 });
  if (entry.phase === "locked") {
    return t("familyTv:pin.locked", { time: entry.lockedUntil ? formatUnlockTime(entry.lockedUntil, language, now) : "—" });
  }
  return null;
}

/** La phrase d'un refus, sur « Qui regarde ? » ou dans la gestion. */
export function refusalMessage(refusal: ProfileRefusal, t: TFunction): string {
  switch (refusal.kind) {
    case "offline":
      return t("familyTv:offline");
    case "unavailable":
      return t("familyTv:unavailable");
    case "disabled":
      return t(refusal.code === "family.guests_disabled" ? "familyTv:guestsDisabled" : "familyTv:disabled");
    case "failed":
      return refusal.code ? t(familyErrorKey(refusal.code)) : t("familyTv:loadFailed");
    case "locked":
      return t("family:errors.pin_locked");
    case "pinInvalid":
      return t("family:errors.pin_invalid");
    case "pinRequired":
      return t("family:errors.pin_required");
    default:
      return t("familyTv:loadFailed");
  }
}
