/**
 * Octave (mobile) — ce que montre le hub « Compte », règle PURE (`accountHubRows.test.ts`). Rien n'y est décidé à nouveau : ce que
 * la Famille offre à ce compte vient d'elle, donc du moteur ; le hub ne fait que ranger.
 */

export type AccountProfileRow = "switchProfile" | "pin" | "manageProfiles";

export interface AccountHubInput {
  /** Ce serveur a la Famille, allumée. */
  family: boolean;
  /** Un autre profil à prendre. */
  canSwitch: boolean;
  /** La Famille a quelque chose à montrer à ce compte. */
  entry: boolean;
  /** L'app est ouverte au nom d'un profil : gérer la famille est un geste du compte. */
  profileSession: boolean;
  /** Le code PIN : `null` tant que la Famille n'a pas répondu, ou si elle ne le propose pas. */
  pin: { shown: boolean } | null;
  /** Le serveur répond : son code PIN ne s'enregistre pas sans lui (la ligne disparaît, comme « Changer de profil »). */
  online: boolean;
}

/** Les lignes du groupe « Profil », dans l'ordre : changer, son code, gérer la famille. */
export function accountProfileRows({ family, canSwitch, entry, profileSession, pin, online }: AccountHubInput): AccountProfileRow[] {
  const rows: AccountProfileRow[] = [];
  if (family && canSwitch) rows.push("switchProfile");
  if (online && pin?.shown) rows.push("pin");
  if (family && entry && !profileSession) rows.push("manageProfiles");
  return rows;
}
