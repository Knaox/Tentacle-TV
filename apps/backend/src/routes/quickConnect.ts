import type { FastifyPluginAsync, FastifyRequest } from "fastify";
import { z } from "zod";
import { getRealClientIp, isPrivateIp } from "../services/networkUtils";
import { capabilityGate } from "../serverCapabilities/declaredCapabilities";
import { offerSessionCookie } from "./authCookie";
import { quickConnectAccountRoutes } from "./quickConnectAccount";
import { knownServerAddresses, quickConnectFeatures, serverIdentity } from "../quickConnect/quickConnectSettings";
import { B64URL_32, quickConnectRequests, startQuickConnectSweeper, verifierOf } from "../quickConnect/requestStore";
import { sealFor } from "../quickConnect/sealing";
import { forLog } from "../utils/logSafe";
import {
  QUICK_CONNECT_CODE_TTL_S,
  QUICK_CONNECT_KINDS,
  QUICK_CONNECT_POLL_INTERVAL_S,
  quickConnectGrantOf,
  type QuickConnectClaimReply,
  type QuickConnectDelivered,
  type QuickConnectInitiateReply,
  type QuickConnectRefusalCode,
} from "../quickConnect/quickConnectContract";

/**
 * LA CONNEXION RAPIDE, côté NOUVEL APPAREIL (capacité `account.quickConnect`,
 * contrat `quickConnect/quickConnectContract.ts`) — sans session :
 *
 * - `POST /initiate` : l'appareil dépose l'empreinte de son secret (et sa clé
 *   publique), reçoit le code à afficher ;
 * - `POST /claim` : il relève avec son SECRET, dans le corps ; validée, sa
 *   session lui est remise UNE fois — scellée pour sa clé s'il en a donné une.
 *
 * La validation (session personnelle) est dans `quickConnectAccount.ts`.
 * Aucun chemin ne porte de valeur ; aucun refus ne dit si un secret existe.
 */

const text = (max: number) => z.string().trim().min(1).max(max);

const initiateSchema = z.object({
  kind: z.enum(QUICK_CONNECT_KINDS),
  deviceName: text(64),
  client: text(64).optional(),
  // La valeur finit dans un en-tête HTTP (cf. `auth.ts`).
  deviceId: z.string().regex(/^[A-Za-z0-9_-]{1,64}$/).optional(),
  version: text(32).optional(),
  verifier: z.string().regex(B64URL_32),
  key: z.string().regex(B64URL_32).optional(),
});

const claimSchema = z.object({ secret: z.string().min(32).max(128) });

const refusal = (error: QuickConnectRefusalCode) => ({ error });

/** L'adresse par laquelle la requête est arrivée, telle que ce serveur l'a vue. */
export function reachedOrigin(request: FastifyRequest): string | null {
  try {
    const url = new URL(`${request.protocol}://${request.host}`);
    return url.protocol === "http:" || url.protocol === "https:" ? url.origin : null;
  } catch {
    return null;
  }
}

export const quickConnectRoutes: FastifyPluginAsync = async (app) => {
  // Sans la capacité, ces routes n'existent pas sur ce serveur.
  app.addHook("onRequest", capabilityGate("account.quickConnect"));
  startQuickConnectSweeper();
  await app.register(quickConnectAccountRoutes);

  app.post("/initiate", { config: { rateLimit: { max: 10, timeWindow: "1 hour" } } }, async (request, reply) => {
    const parsed = initiateSchema.safeParse(request.body);
    if (!parsed.success) return reply.status(400).send(refusal("invalid_request"));
    const body = parsed.data;
    // Une clé que X25519 refuserait est écartée ici, pas au moment de sceller la session.
    if (body.key && !sealFor(body.key, Buffer.alloc(1))) return reply.status(400).send(refusal("invalid_request"));
    const features = quickConnectFeatures();
    if (!features.enabled) return reply.status(403).send(refusal("disabled"));
    if (quickConnectGrantOf(body.kind) === "account" && !features.account) {
      return reply.status(403).send(refusal("account_sessions_unavailable"));
    }
    const client = getRealClientIp(request);
    const created = quickConnectRequests.create({
      ...body,
      origin: isPrivateIp(client) ? "local" : "remote",
      via: "server",
      clientBucket: client,
    });
    if (!created) return reply.status(429).send(refusal("too_many_requests"));
    request.log.info(`[quick-connect] demande créée — ${forLog(created.kind)}, ${forLog(created.origin)}`);
    const answer: QuickConnectInitiateReply = {
      code: created.code,
      expiresIn: QUICK_CONNECT_CODE_TTL_S,
      interval: QUICK_CONNECT_POLL_INTERVAL_S,
      ...(await serverIdentity()),
    };
    return answer;
  });

  // Une TV relève toutes les deux secondes : 120/min laisse plusieurs appareils derrière une box.
  app.post("/claim", { config: { rateLimit: { max: 120, timeWindow: "1 minute" } } }, async (request, reply): Promise<QuickConnectClaimReply | unknown> => {
    reply.header("Cache-Control", "no-store");
    const parsed = claimSchema.safeParse(request.body);
    if (!parsed.success) return reply.status(400).send(refusal("invalid_request"));
    const pending = quickConnectRequests.findByVerifier(verifierOf(parsed.data.secret));
    // Un secret inconnu ne se distingue pas d'une demande expirée.
    if (!pending) return { status: "expired" };
    if (pending.state === "pending") return { status: "pending", interval: QUICK_CONNECT_POLL_INTERVAL_S };
    // Refusée ou validée : la demande quitte le magasin AVANT toute attente — une seule remise.
    quickConnectRequests.remove(pending.id);
    if (pending.state === "denied" || !pending.approval) return { status: "denied" };

    let session;
    try {
      session = await pending.approval.deliver();
    } catch (error) {
      request.log.warn(`[quick-connect] session non remise — ${(error as Error)?.message ?? "échec"}`);
      await pending.approval.discard().catch(() => undefined);
      return { status: "expired" };
    }
    const reachedAt = reachedOrigin(request);
    const home = pending.origin === "local" || isPrivateIp(getRealClientIp(request));
    const { serverId } = await serverIdentity();
    const delivered: QuickConnectDelivered = {
      ...session,
      server: { serverId, reachedAt, addresses: knownServerAddresses({ home, reachedAt }) },
    };
    request.log.info(`[quick-connect] session remise — ${forLog(pending.kind)}, ${forLog(pending.origin)}${pending.key ? ", scellée" : ""}`);
    if (pending.key) {
      // Une clé donnée : la session ne part JAMAIS en clair (la clé a été éprouvée à la demande).
      const sealed = sealFor(pending.key, Buffer.from(JSON.stringify(delivered), "utf8"));
      return sealed ? { status: "approved", sealed } : { status: "expired" };
    }
    // Un navigateur reçoit son cookie de session, comme à la connexion par mot de passe.
    if (session.session === "account") offerSessionCookie(request, reply, session.AccessToken);
    return { status: "approved", delivered };
  });
};
