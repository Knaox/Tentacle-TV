/**
 * Les règles PURES de l'accès du compte sur le mobile (docs/DROITS-UTILISATEURS.md
 * § 9.1 et § 9.10) : les sorties de la page d'un compte bloqué, et l'écran à
 * quitter (lecteur, bande-annonce).
 */

export type AccountAccessAction = "switchProfile" | "signOut" | "changeServer";

/** Une session de profil : « Changer de profil » (retour au compte) ; sinon se déconnecter ou changer de serveur. */
export function accountAccessActions(profileSession: boolean): AccountAccessAction[] {
  return profileSession ? ["switchProfile", "signOut"] : ["signOut", "changeServer"];
}

/** Les écrans qui lisent un média (flux du serveur ou titre gardé, bande-annonce) : ils se
 *  ferment quand la page paraît — la lecture ne reprend pas d'elle-même. */
export function isPlaybackRoute(pathname: string): boolean {
  return /^\/(watch|trailer)(\/|$)/.test(pathname);
}
