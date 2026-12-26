/**
 * Ce que l'app oublie quand la session change — d'où que vienne le changement (connexion, déconnexion,
 * profil, fin confirmée par le serveur). Une seule place : les gestes n'ont plus à y penser.
 *
 * - un autre compte ou un autre serveur : rien de ce qui est en cache n'est à lui ;
 * - le même compte sous un jeton neuf (reconnexion) : les requêtes se refont, l'écran reste — mais APRÈS le rendu
 *   qui suit : relancées tout de suite, elles partiraient avec le jeton que chaque écran tenait, le refusé.
 */
import { switchWtSession } from "@tentacle-tv/api-client";
import { queryClient } from "../providers/queryClient";
import { setSessionExpired } from "../auth/sessionState";
import { onSessionChange } from "./appSession";

onSessionChange(({ previous, session, identity, token }) => {
  if (session.mode !== null) setSessionExpired(false);
  if (identity) {
    // D'une session à l'autre (un profil) : l'ancienne quitte sa salle Watch Together, la socket se
    // rouvre au nom de la nouvelle — sans quoi un profil créait une salle tenue par le compte.
    if (previous.mode !== null && session.mode === "server") switchWtSession(session.token);
    if (previous.mode !== null) queryClient.clear();
    else void queryClient.invalidateQueries();
  } else if (token) setTimeout(() => void queryClient.invalidateQueries(), 0);
});
