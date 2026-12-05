/**
 * Octave — les routes d'ENRICHIR (capacité `music.enrich`, contrat `musicSuggestions.ts`) : l'état d'une playlist
 * pour le compte, la bascule, « Autres suggestions », une suggestion qui quitte la liste, « Ne plus proposer ».
 * Chacune rend l'état APRÈS le geste. Une playlist que le compte ne voit pas : 404, rien ne trahit son existence.
 */

import type { FastifyInstance, FastifyReply, FastifyRequest } from "fastify";
import { isCapabilityDeclared } from "../../../serverCapabilities/declaredCapabilities";
import { isJellyfinId } from "../../jellyfin/musicJellyfin";
import { userOf, viewOf } from "../../routes/requestView";
import { dropSuggestion, enrichState, refreshEnrich, setEnrich, type EnrichCall, type EnrichOutcome } from "./enrichService";

const STATUS = { not_found: 404, unavailable: 503, not_offered: 409, not_enabled: 409 } as const;
const SUGGESTION_ID = /^[A-Za-z0-9_-]{1,40}$/;

function answer(reply: FastifyReply, outcome: EnrichOutcome) {
  reply.header("cache-control", "private, no-store");
  return outcome.ok ? outcome.state : reply.status(STATUS[outcome.failure]).send({ error: outcome.failure });
}

async function callOf(request: FastifyRequest, playlistId: string): Promise<EnrichCall> {
  return { view: await viewOf(request), user: userOf(request), playlistId };
}

type PlaylistParams = { Params: { id: string } };
type SuggestionParams = { Params: { id: string; suggestionId: string } };

export function musicEnrichRoutes(app: FastifyInstance): void {
  // Sous la version de la capacité, ces routes n'existent pas (comme toute route de `music.library`).
  app.addHook("onRequest", async (_request, reply) => {
    if (!isCapabilityDeclared("music.enrich")) return reply.status(404).send({ error: "not_available" });
  });

  app.get<PlaylistParams>("/playlists/:id/enrich", async (request, reply) => {
    if (!isJellyfinId(request.params.id)) return reply.status(404).send({ error: "not_found" });
    return answer(reply, await enrichState(await callOf(request, request.params.id)));
  });

  app.put<PlaylistParams & { Body: { enabled?: unknown } }>("/playlists/:id/enrich", async (request, reply) => {
    const enabled = request.body?.enabled;
    if (typeof enabled !== "boolean") return reply.status(400).send({ error: "invalid_input" });
    if (!isJellyfinId(request.params.id)) return reply.status(404).send({ error: "not_found" });
    return answer(reply, await setEnrich(await callOf(request, request.params.id), enabled));
  });

  app.post<PlaylistParams>("/playlists/:id/enrich/refresh", async (request, reply) => {
    if (!isJellyfinId(request.params.id)) return reply.status(404).send({ error: "not_found" });
    return answer(reply, await refreshEnrich(await callOf(request, request.params.id)));
  });

  app.delete<SuggestionParams>("/playlists/:id/enrich/suggestions/:suggestionId", async (request, reply) => {
    if (!isJellyfinId(request.params.id) || !SUGGESTION_ID.test(request.params.suggestionId)) return reply.status(404).send({ error: "not_found" });
    return answer(reply, await dropSuggestion(await callOf(request, request.params.id), request.params.suggestionId, false));
  });

  app.post<SuggestionParams>("/playlists/:id/enrich/suggestions/:suggestionId/block", async (request, reply) => {
    if (!isJellyfinId(request.params.id) || !SUGGESTION_ID.test(request.params.suggestionId)) return reply.status(404).send({ error: "not_found" });
    return answer(reply, await dropSuggestion(await callOf(request, request.params.id), request.params.suggestionId, true));
  });
}
