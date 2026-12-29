/** Les écrans qui lisent un média (flux du serveur ou titre gardé, bande-annonce) : ils se ferment quand la page d'un compte
 *  bloqué paraît — la lecture ne reprend pas d'elle-même. */
export function isPlaybackRoute(pathname: string): boolean {
  return /^\/(watch|trailer)(\/|$)/.test(pathname);
}
