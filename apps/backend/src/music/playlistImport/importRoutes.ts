/**
 * Octave — `POST /api/music/import` et son suivi (capacité
 * `music.playlistImport`). Mêmes droits que « Nouvelle playlist » (la porte
 * d'Octave, puis un compte qui voit la musique) : la playlist est créée AU
 * NOM du compte de la session, privée — profil de la Famille et « voir en tant
 * que » compris, comme une playlist faite à la main (11/12 : l'import y était
 * refusé alors que « Nouvelle playlist » passait). Le lien d'un autre Tentacle
 * reste au droit du partage, que « voir en tant que » n'a pas. Seul ce compte
 * lit l'avancée de SON import.
 */

import type { FastifyInstance } from "fastify";
import { capabilityGate } from "../../serverCapabilities/declaredCapabilities";
import { createPlaylist } from "../playlists/playlistService";
import { userOf, viewOf } from "../routes/requestView";
import { userView } from "../view/viewContext";
import { networkFetcher } from "./importFetch";
import { getImport, startImport, type ImportDeps } from "./importJobs";
import { parseImportRequest } from "./importInput";
import { savePlaylistSource } from "../playlistSource/sourceStore";
import { mayUsePlaylistShares } from "../playlistShare/shareRight";

const gate = capabilityGate("music.playlistImport");

/**
 * Le corps le plus gros admis : un texte collé au plafond (`MUSIC_IMPORT_LIMITS.text`) ou une playlist déjà lue de
 * 100 000 titres (~400 o chacun). Dit ICI, jamais hérité : le défaut de Fastify (1 Mo) ne tient pas 9 000 titres.
 */
export const IMPORT_BODY_LIMIT = 48 * 1024 * 1024;

const deps: ImportDeps & { mayImportShare: typeof mayUsePlaylistShares } = {
  fetcher: networkFetcher,
  view: userView,
  create: createPlaylist,
  remember: savePlaylistSource,
  mayImportShare: mayUsePlaylistShares,
};

export function musicImportRoutes(app: FastifyInstance, overrides: Partial<typeof deps> = {}): void {
  const used = { ...deps, ...overrides };

  app.post("/import", { onRequest: gate, bodyLimit: IMPORT_BODY_LIMIT, config: { rateLimit: { max: 20, timeWindow: 10 * 60_000 } } }, async (request, reply) => {
    const parsed = parseImportRequest(request.body);
    if (!parsed.ok) return reply.status(400).send({ error: parsed.refusal });
    // Le lien d'un autre Tentacle : le droit du partage (règle 15) — sans lui, comme un lien inconnu.
    if (parsed.value.input.kind === "url" && parsed.value.input.url.source === "tentacle" && !(await used.mayImportShare(userOf(request)))) {
      return reply.status(400).send({ error: "unsupported_url" });
    }
    const view = await viewOf(request);
    if (view.access.mode === "none") return reply.status(404).send({ error: "not_found" });
    const started = startImport(userOf(request).userId, parsed.value, used);
    if (!started.ok) return reply.status(429).send({ error: "busy" });
    return reply.status(202).send({ jobId: started.jobId });
  });

  app.get<{ Params: { jobId: string } }>("/import/:jobId", { onRequest: gate }, async (request, reply) => {
    reply.header("cache-control", "private, no-store");
    const job = getImport(userOf(request).userId, request.params.jobId);
    return job ?? reply.status(404).send({ error: "not_found" });
  });
}
