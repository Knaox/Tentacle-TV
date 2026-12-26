/**
 * Ce que décide la garde d'authentification (`AuthRedirect`) : la route où
 * envoyer, ou `null` pour rester. Module PUR (ni React Native ni Expo) :
 * testé sous vitest.
 */
import type { AppSession } from "../session/appSession";

export type AuthRoute = "/(auth)/server-setup" | "/(auth)/login" | "/(tabs)";

export interface AuthState {
  /** Le premier segment est `(auth)`, le second est l'écran visé. */
  segments: readonly string[];
  session: Pick<AppSession, "mode" | "serverUrl">;
  /** Un Jellyfin est choisi pour s'y connecter en direct (`entry/jellyfinTarget.ts`) : il n'a pas d'adresse gardée. */
  jellyfinChosen: boolean;
}

/**
 * Une session, c'est un jeton ET le compte qui va avec (`readAppSession`). Un jeton seul (celui qu'une
 * réinstallation retrouve dans le trousseau iOS, cf. `storage/freshInstall.ts`) ouvrait l'accueil d'un
 * utilisateur inconnu — « Session non initialisée — userId est null ». En direct, il n'y a pas de
 * serveur Tentacle, et c'est une session comme une autre.
 */
export function resolveAuthRoute({ segments, session, jellyfinChosen }: AuthState): AuthRoute | null {
  const inAuthGroup = segments[0] === "(auth)";
  const screen = inAuthGroup ? segments[1] : undefined;
  if (session.mode !== null) return inAuthGroup ? "/(tabs)" : null;
  // Personne : le choix du serveur s'il n'y en a pas, sinon sa connexion.
  if (!session.serverUrl && !jellyfinChosen) return screen === "server-setup" ? null : "/(auth)/server-setup";
  // Un Jellyfin choisi (ou celui qu'on vient de quitter) : sa connexion, même depuis le choix du serveur.
  if (jellyfinChosen && screen === "server-setup") return "/(auth)/login";
  return inAuthGroup ? null : "/(auth)/login";
}
