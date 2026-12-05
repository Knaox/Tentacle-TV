/**
 * Octave — la LECTURE CONTINUE (capacité `music.suggestions`, contrat `musicSuggestions.ts`) : la suite d'une file
 * qui se termine. `POST /api/music/suggestions` — des graines, des exclusions, un nombre → des titres lisibles.
 * Une liste vide n'est pas une erreur : rien à proposer, la lecture s'arrête comme avant.
 */

import type { FastifyInstance } from "fastify";
import { isCapabilityDeclared } from "../../serverCapabilities/declaredCapabilities";
import { parseSuggestionsRequest } from "../contract/musicSuggestions";
import { userOf, viewOf } from "../routes/requestView";
import { suggestTracks } from "./suggestService";

export function musicSuggestionRoutes(app: FastifyInstance): void {
  // Sous la version de la capacité, cette route n'existe pas (comme toute route de `music.library`).
  app.addHook("onRequest", async (_request, reply) => {
    if (!isCapabilityDeclared("music.suggestions")) return reply.status(404).send({ error: "not_available" });
  });

  app.post("/suggestions", async (request, reply) => {
    const parsed = parseSuggestionsRequest(request.body);
    if (!parsed) return reply.status(400).send({ error: "invalid_input" });
    reply.header("cache-control", "private, no-store");
    return suggestTracks({
      view: await viewOf(request),
      user: userOf(request),
      purpose: "continue",
      seeds: parsed.seeds,
      exclude: parsed.exclude,
      count: parsed.count,
      playlistId: parsed.playlistId,
    });
  });
}
