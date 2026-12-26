import { useEffect } from "react";
import { useRouter, useSegments } from "expo-router";
import { useAppSession } from "@/session/useAppSession";
import { resolveAuthRoute } from "./authRoute";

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

  useEffect(() => {
    if (!ready) return;
    const route = resolveAuthRoute({ segments, session });
    if (route) router.replace(route);
  }, [ready, segments, router, session]);

  return null;
}
