/**
 * Ce que décide la garde d'authentification (`AuthRedirect`) : la route où
 * envoyer, ou `null` pour rester. Module PUR (ni React Native ni Expo) :
 * testé sous vitest.
 */
import type { AppSession } from "../session/appSession";

export type AuthRoute = "/(auth)/server-setup" | "/(auth)/login" | "/(auth)/quick-connect" | "/(tabs)";

export interface AuthState {
  /** Le premier segment est `(auth)`, le second est l'écran visé. */
  segments: readonly string[];
  session: Pick<AppSession, "mode" | "serverUrl">;
  /** Un Jellyfin est choisi pour s'y connecter en direct (`entry/jellyfinTarget.ts`) : il n'a pas d'adresse gardée. */
  jellyfinChosen: boolean;
  /** Un QR code de connexion rapide vient d'être visé (`quickConnect/pendingLink.ts`), et rien ne l'a encore lu. */
  linkWaits?: boolean;
}

/**
 * Une session, c'est un jeton ET le compte qui va avec (`readAppSession`). Un jeton seul (celui qu'une
 * réinstallation retrouve dans le trousseau iOS, cf. `storage/freshInstall.ts`) ouvrait l'accueil d'un
 * utilisateur inconnu — « Session non initialisée — userId est null ». En direct, il n'y a pas de
 * serveur Tentacle, et c'est une session comme une autre.
 */
export function resolveAuthRoute({ segments, session, jellyfinChosen, linkWaits = false }: AuthState): AuthRoute | null {
  const inAuthGroup = segments[0] === "(auth)";
  const screen = inAuthGroup ? segments[1] : undefined;
  if (session.mode !== null) return inAuthGroup ? "/(tabs)" : null;
  // Un QR code visé avant toute connexion ouvre la même page, côté entrée : lui seul sait à quel serveur aller.
  if (segments[0] === "quick-connect" && linkWaits) return "/(auth)/quick-connect";
  if (screen === "quick-connect") return null;
  // Personne : le choix du serveur s'il n'y en a pas, sinon sa connexion.
  if (!session.serverUrl && !jellyfinChosen) return screen === "server-setup" ? null : "/(auth)/server-setup";
  // Un Jellyfin choisi (ou celui qu'on vient de quitter) : sa connexion, même depuis le choix du serveur.
  if (jellyfinChosen && screen === "server-setup") return "/(auth)/login";
  return inAuthGroup ? null : "/(auth)/login";
}

interface StackState {
  key?: string;
  routes: readonly { name?: string; state?: StackState }[];
}

/**
 * Une session finie VIDE la pile : l'action qui la ramène à cette seule route, ou `null` s'il n'y a qu'un écran (la
 * route se remplace alors). `root` : l'état du conteneur, dont le premier écran est la racine d'expo-router
 * (`__root`) et porte la pile de l'app.
 */
export function clearedStack(root: StackState | undefined, route: AuthRoute) {
  const stack = root?.routes[0]?.state;
  if (!stack?.key || stack.routes.length < 2) return null;
  const [group, screen] = route.slice(1).split("/");
  const entry = { name: group, ...(screen ? { state: { index: 0, routes: [{ name: screen }] } } : null) };
  return { type: "RESET" as const, payload: { index: 0, routes: [entry] }, target: stack.key };
}
