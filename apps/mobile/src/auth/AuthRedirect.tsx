import { useEffect, useSyncExternalStore } from "react";
import { useRouter, useSegments } from "expo-router";
import { getAppSession } from "@/session/appSession";
import { useAppSession } from "@/session/useAppSession";
import { resolveAuthRoute } from "./authRoute";
import { restoreEntry } from "./entry/connect";
import { getJellyfinTarget, subscribeJellyfinTarget } from "./entry/jellyfinTarget";

interface Props {
  /** Vrai une fois le stockage hydraté : avant, rien n'est décidé. */
  ready: boolean;
}

/**
 * La garde d'authentification : renvoie vers le choix du serveur, la
 * connexion ou l'accueil selon la SESSION (la décision : `resolveAuthRoute`) —
 * à chaque changement de route, et chaque fois que le moteur ouvre ou ferme la
 * session : une déconnexion, une fin confirmée ou un retour d'un autre serveur
 * n'ont pas à naviguer eux-mêmes. Ne rend rien.
 * Composant à part, et non effet de la racine : `useSegments` fait re-rendre
 * son hôte à CHAQUE navigation — la racine l'était, et avec elle toute l'app,
 * chaque consommateur de ses contextes compris.
 */
export function AuthRedirect({ ready }: Props) {
  const segments = useSegments();
  const router = useRouter();
  const session = useAppSession();
  const jellyfinChosen = useSyncExternalStore(subscribeJellyfinTarget, getJellyfinTarget, getJellyfinTarget) !== null;

  // LANCÉE sans session : le moteur sait à la connexion de quel serveur ramener. Ensuite, chaque geste le dit
  // lui-même (`signOut`, `leaveServer`).
  useEffect(() => {
    if (ready && getAppSession().mode === null) void restoreEntry();
  }, [ready]);

  useEffect(() => {
    if (!ready) return;
    const route = resolveAuthRoute({ segments, session, jellyfinChosen });
    if (route) router.replace(route);
  }, [ready, segments, router, session, jellyfinChosen]);

  return null;
}
