import type { FastifyPluginAsync } from "fastify";
import { requireAuth } from "../middleware/auth";
import type { JellyfinUser } from "../middleware/auth";
import { matchTitles } from "../services/reco/titleMatches";
import { parseTitleRefs } from "../services/reco/titleRefs";

/**
 * POST /api/reco/titles { titles: ["<id Jellyfin>", "movie:603", …] } — une liste DONNÉE (Ma liste) notée
 * pour le compte, sur l'échelle de « Pour vous » (contrat `RecoTitles`, capacité `reco.titles`). Une lecture :
 * le corps n'est là que parce qu'une adresse ne porte pas cinq cents identifiants. Le compte est celui de la
 * session — un profil ou un invité est noté sur SES goûts et ne voit que ce que ses droits montrent.
 */
export const recoTitlesRoutes: FastifyPluginAsync = async (app) => {
  app.addHook("preHandler", requireAuth);

  app.post("/titles", async (request, reply) => {
    const user = (request as unknown as { user: JellyfinUser }).user;
    const refs = parseTitleRefs((request.body as { titles?: unknown } | null)?.titles);
    if (!refs) return reply.code(400).send({ error: "invalid-titles" });
    return matchTitles(user.userId, refs);
  });
};
