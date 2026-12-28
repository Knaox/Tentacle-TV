import { isOctaveTabRoot } from "@tentacle-tv/shared/octave/mode";

/** Les pages d'où le retour quitte l'app : les onglets, la connexion, « Qui regarde ? » (qui tient son propre retour). */
const DOORS: ReadonlySet<string> = new Set(["(tabs)", "(auth)", "who-is-watching"]);

/**
 * Une page ouverte SEULE par une notification ou un lien : le retour du système mène à l'accueil, comme sa flèche, au lieu de
 * fermer l'app. `group` : le premier segment de la route.
 */
export function backGoesHome({ canGoBack, group, pathname }: { canGoBack: boolean; group: string | undefined; pathname: string }): boolean {
  if (canGoBack || pathname === "/" || group === undefined) return false;
  return !DOORS.has(group) && !isOctaveTabRoot(pathname);
}
