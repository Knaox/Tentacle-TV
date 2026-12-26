import { useEffect, useSyncExternalStore } from "react";
import { useNavigationContainerRef, useRouter, useSegments } from "expo-router";
import { getAppSession } from "@/session/appSession";
import { linkWaits } from "@/quickConnect/pendingLink";
import { useAppSession } from "@/session/useAppSession";
import { clearedStack, resolveAuthRoute } from "./authRoute";
import { restoreEntry } from "./entry/connect";
import { getJellyfinTarget, subscribeJellyfinTarget } from "./entry/jellyfinTarget";

/** La galerie du kit s'ouvre sans session, dans les builds du chantier seulement (`app/dev/kit.tsx`). */
const GALLERY = __DEV__ || process.env.EXPO_PUBLIC_TENTACLE_GALLERY === "1";

interface Props {
  /** Vrai une fois le stockage hydraté : avant, rien n'est décidé. */
  ready: boolean;
}

/**
 * La garde d'authentification : renvoie vers le choix du serveur, la
 * connexion ou l'accueil selon la SESSION (la décision : `resolveAuthRoute`) —
 * à chaque changement de route, et chaque fois que le moteur ouvre ou ferme la
 * session : une déconnexion, une fin confirmée ou un retour d'un autre serveur
 * n'ont pas à naviguer eux-mêmes. Une session qui finit VIDE la pile : rien des
 * pages du compte ne reste monté derrière la connexion. Ne rend rien.
 * Composant à part, et non effet de la racine : `useSegments` fait re-rendre
 * son hôte à CHAQUE navigation — la racine l'était, et avec elle toute l'app,
 * chaque consommateur de ses contextes compris.
 */
export function AuthRedirect({ ready }: Props) {
  const segments = useSegments();
  const router = useRouter();
  const container = useNavigationContainerRef();
  const session = useAppSession();
  const jellyfinChosen = useSyncExternalStore(subscribeJellyfinTarget, getJellyfinTarget, getJellyfinTarget) !== null;

  // LANCÉE sans session : le moteur sait à la connexion de quel serveur ramener. Ensuite, chaque geste le dit
  // lui-même (`signOut`, `leaveServer`).
  useEffect(() => {
    if (ready && getAppSession().mode === null) void restoreEntry();
  }, [ready]);

  useEffect(() => {
    if (!ready || (GALLERY && segments[0] === "dev")) return;
    const route = resolveAuthRoute({ segments, session, jellyfinChosen, linkWaits: linkWaits() });
    if (!route) return;
    const cleared = container.isReady() ? clearedStack(container.getRootState(), route) : null;
    if (cleared) container.dispatch(cleared);
    else router.replace(route);
  }, [ready, segments, router, container, session, jellyfinChosen]);

  return null;
}
