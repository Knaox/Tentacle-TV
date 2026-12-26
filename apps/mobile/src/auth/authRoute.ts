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
}

/**
 * Une session, c'est un jeton ET le compte qui va avec (`readAppSession`). Un jeton seul (celui qu'une
 * réinstallation retrouve dans le trousseau iOS, cf. `storage/freshInstall.ts`) ouvrait l'accueil d'un
 * utilisateur inconnu — « Session non initialisée — userId est null ». En direct, il n'y a pas de
 * serveur Tentacle, et c'est une session comme une autre.
 */
export function resolveAuthRoute({ segments, session }: AuthState): AuthRoute | null {
  const inAuthGroup = segments[0] === "(auth)";
  const screen = inAuthGroup ? segments[1] : undefined;
  if (session.mode !== null) return inAuthGroup ? "/(tabs)" : null;
  // Personne : le choix du serveur s'il n'y en a pas, sinon sa connexion.
  if (!session.serverUrl) return screen === "server-setup" ? null : "/(auth)/server-setup";
  return inAuthGroup ? null : "/(auth)/login";
}
