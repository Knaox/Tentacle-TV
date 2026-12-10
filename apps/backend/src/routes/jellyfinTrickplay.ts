import type { FastifyPluginAsync } from "fastify";
import { accountAccessRefusal } from "../services/accountAccess/accountAccessState";
import { Readable } from "stream";
import { z } from "zod";
import { getJellyfinUrl, getJellyfinApiKey } from "../services/configStore";
import { pairedDeviceStatus, revokedReplyFor } from "../services/pairedDeviceStatus";
import { jellyfinAuthHeaders, tokenFromAuthHeaders, tokenFromQuery } from "../services/jellyfinAuth";
import { itemRefused } from "./jellyfinProxy/streamAccess";
import { chooseSessionToken } from "../services/sessionTokenChoice";

const ParamsSchema = z.object({
  itemId: z.string().min(1).max(64).regex(/^[A-Za-z0-9-]+$/),
  width: z.coerce.number().int().positive().max(4096),
  index: z.coerce.number().int().nonnegative().max(10_000),
});

const QuerySchema = z.object({
  mediaSourceId: z.string().min(1).max(64).regex(/^[A-Za-z0-9-]+$/).optional(),
  // Jeton en query pour les <img> et background-image, qui ne posent ni
  // en-tête ni cookie tiers : `api_key` (clients anciens) ou `ApiKey`.
  api_key: z.string().min(1).optional(),
  ApiKey: z.string().min(1).optional(),
});

// `private` : la tuile dépend des droits du compte, aucun cache partagé ne la garde.
const TRICKPLAY_CACHE_CONTROL = "private, max-age=31536000, immutable";
const FETCH_TIMEOUT_MS = 30_000;

/**
 * Proxy a single Trickplay tile JPEG from Jellyfin with long-lived cache headers.
 * Path: GET /api/jellyfin/items/:itemId/trickplay/:width/:index.jpg
 */
export const jellyfinTrickplayRoutes: FastifyPluginAsync = async (app) => {
  app.get("/items/:itemId/trickplay/:width/:index.jpg", async (request, reply) => {
    const jellyfinUrl = getJellyfinUrl();
    if (!jellyfinUrl) {
      return reply.status(503).send({ message: "Jellyfin not configured" });
    }

    const params = ParamsSchema.parse(request.params);
    const query = QuerySchema.parse(request.query);

    // Auth : en-têtes Jellyfin (anciens ou `MediaBrowser`), puis le cookie ou le
    // jeton en query, départagés comme au proxy (cf. incomingAuth : la tuile d'un
    // profil, `api_key=<son jeton>`, l'emporte sur le cookie de connexion du
    // compte que garde le téléphone). Un JWT Tentacle est remplacé par la clé
    // admin ; un jeton Jellyfin natif passe tel quel.
    const cookieToken = (request as { cookies?: Record<string, string> }).cookies?.tentacle_token;
    const incomingToken = tokenFromAuthHeaders(request.headers)
      || chooseSessionToken(cookieToken || undefined, tokenFromQuery(request.query as Record<string, unknown>));
    if (!incomingToken) {
      return reply.status(401).send({ message: "Unauthorized" });
    }
    // Un jeton d'appareil n'obtient la clé admin que si son jumelage existe encore.
    const device = await pairedDeviceStatus(incomingToken);
    if (device.status === "revoked") return reply.status(401).send(revokedReplyFor(device.payload));
    if (device.status === "unreachable") return reply.status(503).send({ message: "Base de données indisponible" });
    // Désactivé ou hors plage : rien, même la vignette (cf. accountAccessState).
    const blocked = device.status === "paired" ? await accountAccessRefusal(device.payload.userId) : null;
    if (blocked) return reply.status(403).send(blocked);
    // Une vignette montre le titre : elle ne part que vers un compte qui le voit
    // (cf. streamAccess) — Jellyfin la servirait à tout jeton.
    if (await itemRefused(params.itemId, incomingToken, device.status === "paired" ? device.payload.userId : null)) {
      return reply.status(404).send({ message: "Trickplay tile not found" });
    }
    const adminKey = getJellyfinApiKey();
    const jellyfinToken = device.status === "paired" && adminKey ? adminKey : incomingToken;

    // Chaque morceau venu du client est revalidé ICI, devant l'appel, par une expression
    // ancrée (le schéma zod le garantit déjà, mais CodeQL ne le lit pas : js/request-forgery
    // #371) : la tuile ne peut viser qu'elle-même chez Jellyfin.
    const itemId = params.itemId;
    const width = String(params.width);
    const index = String(params.index);
    const mediaSourceId = query.mediaSourceId;
    if (
      !/^[A-Za-z0-9-]{1,64}$/.test(itemId) ||
      !/^[0-9]{1,4}$/.test(width) ||
      !/^[0-9]{1,5}$/.test(index) ||
      (mediaSourceId !== undefined && !/^[A-Za-z0-9-]{1,64}$/.test(mediaSourceId))
    ) {
      return reply.status(400).send({ message: "Invalid trickplay tile" });
    }
    const url = new URL(`${jellyfinUrl}/Videos/${encodeURIComponent(itemId)}/Trickplay/${width}/${index}.jpg`);
    if (mediaSourceId !== undefined) {
      url.searchParams.set("mediaSourceId", mediaSourceId);
    }

    try {
      const response = await fetch(url, {
        method: "GET",
        headers: jellyfinAuthHeaders(jellyfinToken),
        signal: AbortSignal.timeout(FETCH_TIMEOUT_MS),
      });

      if (response.status === 404) {
        return reply.status(404).send({ message: "Trickplay tile not found" });
      }
      if (response.status >= 400) {
        const body = await response.text();
        request.log.warn(
          { status: response.status, url: url.pathname, body: body.substring(0, 200) },
          "Jellyfin trickplay error",
        );
        return reply.status(response.status).send(body);
      }
      if (!response.body) {
        return reply.status(502).send({ message: "Empty trickplay response" });
      }

      reply.status(200);
      const contentType = response.headers.get("content-type") ?? "image/jpeg";
      reply.header("content-type", contentType);
      reply.header("cache-control", TRICKPLAY_CACHE_CONTROL);

      return reply.send(Readable.fromWeb(response.body as Parameters<typeof Readable.fromWeb>[0]));
    } catch (err) {
      if (err instanceof DOMException && err.name === "TimeoutError") {
        return reply.status(504).send({ message: "Jellyfin timeout" });
      }
      const msg = err instanceof Error ? err.message : "Proxy error";
      request.log.error({ url: url.pathname, error: msg }, "Trickplay proxy error");
      // La cause au journal ; au client, le seul fait (ni hôte, ni port de Jellyfin).
      return reply.status(502).send({ message: "Proxy error" });
    }
  });
};
