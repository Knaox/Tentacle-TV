import type { FastifyPluginAsync, FastifyReply, FastifyRequest } from "fastify";
import { z } from "zod";
import { getTokenFromRequest, requireAuth, type JellyfinUser } from "../middleware/auth";
import { getRealClientIp, isPrivateIp } from "../services/networkUtils";
import { derivedPrivateUrl } from "../remoteAccess/pairingAddress";
import { hostLanAddress } from "../setup/jellyfin/hostLanAddress";
import { approveRequest } from "../quickConnect/approval";
import { resolveRelayCode } from "../quickConnect/relayClient";
import { quickConnectFeatures, quickConnectSettings, saveQuickConnectSettings } from "../quickConnect/quickConnectSettings";
import { B64URL_32, quickConnectRequests, type QuickConnectRequest } from "../quickConnect/requestStore";
import { sealFor } from "../quickConnect/sealing";
import { listQuickConnectSessions, revokeQuickConnectSession } from "../quickConnect/sessionRegistry";
import {
  parseQuickConnectCode,
  quickConnectGrantOf,
  type QuickConnectApproveReply,
  type QuickConnectLookupReply,
  type QuickConnectRefusalCode,
} from "../quickConnect/quickConnectContract";

/**
 * LA CONNEXION RAPIDE, côté APPAREIL DÉJÀ CONNECTÉ : trouver la demande
 * (`/lookup`), la valider (`/approve`) ou la refuser (`/deny`), lister et
 * révoquer les sessions ouvertes par code, régler la fonction.
 *
 * Une session PERSONNELLE, et elle seule : ni une TV jumelée, ni une session
 * de profil, ni « voir en tant que » — refusées ici, quoi que montre
 * l'interface. On valide toujours pour SON compte.
 */

const refusal = (error: QuickConnectRefusalCode) => ({ error });
const userOf = (request: FastifyRequest) => (request as unknown as { user: JellyfinUser }).user;

async function requirePersonalSession(request: FastifyRequest, reply: FastifyReply) {
  await requireAuth(request, reply);
  if (reply.sent) return;
  if (userOf(request)?.session !== "personal") return reply.status(403).send(refusal("personal_session_required"));
}

/** 30 gestes par heure et par compte, en plus de la limite par adresse des routes. */
const HOURLY_MAX = 30;
const gestures = new Map<string, number[]>();
function overHourlyLimit(userId: string, now: number = Date.now()): boolean {
  const recent = (gestures.get(userId) ?? []).filter((at) => now - at < 3_600_000);
  recent.push(now);
  gestures.set(userId, recent);
  if (gestures.size > 2_000) for (const [key, times] of gestures) if (times.every((at) => now - at >= 3_600_000)) gestures.delete(key);
  return recent.length > HOURLY_MAX;
}

const lookupSchema = z.object({ code: z.string().min(4).max(24), key: z.string().regex(B64URL_32).optional() });
const requestSchema = z.object({ requestId: z.string().regex(/^[0-9a-f]{32}$/) });
const settingsSchema = z.object({ enabled: z.boolean().optional(), account: z.boolean().optional(), relay: z.boolean().optional() });

const limited = { config: { rateLimit: { max: 10, timeWindow: "1 minute" } }, preHandler: [requirePersonalSession] };

/** Un code du relais : résolu chez lui, puis gardé ici comme une demande. */
async function relayRequest(code: string, userId: string): Promise<QuickConnectRequest | QuickConnectRefusalCode> {
  const known = quickConnectRequests.findByCode(code);
  if (known) return known;
  if (!quickConnectFeatures().relay) return "relay_unavailable";
  const resolved = await resolveRelayCode(code);
  if (!resolved.ok) return resolved.reason === "unknown" ? "unknown_code" : "relay_unavailable";
  const { answerKey, sameNetwork, key, ...device } = resolved.request;
  const created = quickConnectRequests.create({
    ...device,
    // Une clé que X25519 refuserait ne vaut pas clé.
    key: key && sealFor(key, Buffer.alloc(1)) ? key : undefined,
    origin: sameNetwork ? "local" : "remote",
    via: "relay",
    clientBucket: `account:${userId}`,
    code,
    relayAnswerKey: answerKey,
  });
  return created ?? "too_many_requests";
}

export const quickConnectAccountRoutes: FastifyPluginAsync = async (app) => {
  app.post("/lookup", limited, async (request, reply): Promise<QuickConnectLookupReply | unknown> => {
    const user = userOf(request);
    const parsed = lookupSchema.safeParse(request.body);
    const code = parsed.success ? parseQuickConnectCode(parsed.data.code) : null;
    if (!parsed.success || !code) return reply.status(404).send(refusal("unknown_code"));
    if (!quickConnectFeatures().enabled) return reply.status(403).send(refusal("disabled"));
    if (overHourlyLimit(user.userId)) return reply.status(429).send(refusal("too_many_requests"));
    const found = code.via === "server" ? (quickConnectRequests.findByCode(code.code) ?? "unknown_code") : await relayRequest(code.code, user.userId);
    if (typeof found === "string") {
      const status = found === "relay_unavailable" ? 502 : found === "too_many_requests" ? 429 : 404;
      return reply.status(status).send(refusal(found));
    }
    if (found.state !== "pending") return reply.status(409).send(refusal("already_approved"));
    // La clé LUE SUR L'ÉCRAN (QR code) doit être celle de la demande : sinon elle a été altérée en chemin.
    const scanned = parsed.data.key;
    if (scanned && scanned !== found.key) {
      request.log.warn(`[quick-connect] clé différente de celle de la demande — ${found.kind}, ${found.origin}, ${found.via}`);
      return reply.status(409).send(refusal("key_mismatch"));
    }
    return {
      requestId: found.id,
      kind: found.kind,
      deviceName: found.deviceName,
      grants: quickConnectGrantOf(found.kind),
      origin: found.origin,
      via: found.via,
      keyVerified: Boolean(scanned),
      administrator: user.isAdmin,
    };
  });

  app.post("/approve", limited, async (request, reply): Promise<QuickConnectApproveReply | unknown> => {
    const user = userOf(request);
    const parsed = requestSchema.safeParse(request.body);
    const pending = parsed.success ? quickConnectRequests.findById(parsed.data.requestId) : undefined;
    if (!pending) return reply.status(404).send(refusal("unknown_code"));
    if (overHourlyLimit(user.userId)) return reply.status(429).send(refusal("too_many_requests"));
    const token = getTokenFromRequest(request);
    if (!token) return reply.status(403).send(refusal("personal_session_required"));
    const clientIsPrivate = isPrivateIp(getRealClientIp(request));
    const localUrl = derivedPrivateUrl({ clientIsPrivate, protocol: request.protocol, host: request.host, lanAddress: hostLanAddress() });
    const outcome = await approveRequest(pending, { userId: user.userId, username: user.username, isAdmin: user.isAdmin, token, localUrl });
    if (!outcome.ok) return reply.status(outcome.status).send(outcome.body);
    return { approved: true, deviceName: outcome.deviceName };
  });

  app.post("/deny", limited, async (request, reply) => {
    const parsed = requestSchema.safeParse(request.body);
    const denied = parsed.success ? quickConnectRequests.deny(parsed.data.requestId) : null;
    if (!denied) return reply.status(404).send(refusal("unknown_code"));
    request.log.info(`[quick-connect] refusée — ${denied.kind}, ${denied.origin}`);
    return { denied: true };
  });

  // Les sessions de COMPTE ouvertes par code : les siennes ; toutes pour un administrateur (`?all=1`).
  app.get("/sessions", { preHandler: [requirePersonalSession] }, async (request, reply) => {
    reply.header("Cache-Control", "private, no-store");
    const user = userOf(request);
    const all = user.isAdmin && (request.query as { all?: string } | undefined)?.all === "1";
    return listQuickConnectSessions(all ? null : user.userId);
  });

  app.delete("/sessions/:id", { preHandler: [requirePersonalSession] }, async (request, reply) => {
    const user = userOf(request);
    const { id } = request.params as { id: string };
    const outcome = await revokeQuickConnectSession(id, { userId: user.userId, isAdmin: user.isAdmin });
    if (outcome === "missing") return reply.status(404).send(refusal("unknown_code"));
    if (outcome === "retry") return reply.status(502).send(refusal("jellyfin_unreachable"));
    request.log.info(`[quick-connect] session révoquée — par ${user.userId}`);
    return { revoked: true };
  });

  // Les réglages : un administrateur en session personnelle.
  app.get("/settings", { preHandler: [requirePersonalSession] }, async (request, reply) => {
    if (!userOf(request).isAdmin) return reply.status(403).send({ message: "Forbidden" });
    return { settings: quickConnectSettings(), features: quickConnectFeatures() };
  });

  app.put("/settings", { preHandler: [requirePersonalSession] }, async (request, reply) => {
    if (!userOf(request).isAdmin) return reply.status(403).send({ message: "Forbidden" });
    const parsed = settingsSchema.safeParse(request.body);
    if (!parsed.success) return reply.status(400).send(refusal("invalid_request"));
    return { settings: await saveQuickConnectSettings(parsed.data), features: quickConnectFeatures() };
  });
};
