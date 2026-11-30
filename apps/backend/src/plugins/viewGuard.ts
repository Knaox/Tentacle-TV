import type { FastifyReply, FastifyRequest } from "fastify";
import { isValidPluginId } from "../services/pluginManager";
import { isUnderPluginRoot, VIEW_REQUEST_HEADER } from "./views";

/**
 * LA BORNE des vues d'extension, côté serveur (contrat `plugins.views`) : une
 * requête qu'une app fait partir pour une vue porte `X-Tentacle-View: <id>`,
 * et elle ne passe que si son chemin reste sous `/api/plugins/<id>/` — sans
 * segment de remontée, ni encodé (`isUnderPluginRoot`). L'app la borne déjà
 * (le cœur ne fabrique que des chemins sûrs) : c'est la seconde barrière, au
 * cas où une app se tromperait. Une requête sans l'en-tête n'est pas regardée.
 *
 * Refus : 403 `{ error: "view_out_of_bounds" }`, avant toute authentification
 * — le jeton du compte n'atteint jamais une autre route.
 */
export async function pluginViewGuard(request: FastifyRequest, reply: FastifyReply): Promise<unknown> {
  const header = request.headers[VIEW_REQUEST_HEADER];
  if (header === undefined) return;
  const pluginId = typeof header === "string" ? header : null;
  if (!pluginId || !isValidPluginId(pluginId) || !isUnderPluginRoot(pluginId, request.url)) {
    return reply.status(403).send({ error: "view_out_of_bounds" });
  }
}

/**
 * Les routes du CŒUR sous `/api/plugins/` ne sont pas des routes de l'extension :
 * sa configuration, son proxy d'administration, ses outils (`/:id/tools/:tool`),
 * sa mise à jour, son retrait vivent dans le même espace `/api/plugins/<id>/`
 * que les routes qu'elle sert. Sans cette garde, une vue pouvait y envoyer le
 * jeton d'un administrateur (un bouton `call` vers `/tools/yt-dlp`, corps
 * `{ allowed: true }` : l'extension isolée s'ouvrait seule un outil du serveur).
 *
 * Posée sur la PORTÉE des routes du cœur (`routes/plugins.ts`) : toute requête
 * `X-Tentacle-View` qui y arrive est refusée, quelle que soit la route — une
 * route du cœur ajoutée demain l'est d'office. Les routes que l'extension sert
 * elle-même (le relais d'une extension isolée, les routes d'une extension
 * chargée dans le processus) vivent dans d'autres portées : rien n'y change.
 */
export async function coreRouteViewGuard(request: FastifyRequest, reply: FastifyReply): Promise<unknown> {
  if (request.headers[VIEW_REQUEST_HEADER] === undefined) return;
  return reply.status(403).send({ error: "view_out_of_bounds" });
}
