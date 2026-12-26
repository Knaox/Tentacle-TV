import type { FastifyPluginAsync, FastifyReply, FastifyRequest } from "fastify";
import { z } from "zod";
import { capabilityGate } from "../serverCapabilities/declaredCapabilities";
import { getRealClientIp, isPrivateIp } from "../services/networkUtils";
import { isReviewAccount } from "../services/family/familyConfig";
import { derivedPrivateUrl } from "../remoteAccess/pairingAddress";
import { hostLanAddress } from "../setup/jellyfin/hostLanAddress";
import { deviceRequestRefusal, deviceRequestSchema } from "../quickConnect/deviceRequest";
import { joinProofHolds } from "../quickConnect/inviteProof";
import { quickConnectInvites } from "../quickConnect/inviteStore";
import { knownServerAddresses, quickConnectFeatures, serverIdentity } from "../quickConnect/quickConnectSettings";
import { B64URL_32, quickConnectRequests } from "../quickConnect/requestStore";
import { forLog } from "../utils/logSafe";
import { overHourlyLimit, refusal, requirePersonalSession, shownRequest, userOf } from "./quickConnectGuards";
import { QUICK_CONNECT_POLL_INTERVAL_S } from "../quickConnect/quickConnectContract";
import {
  QUICK_CONNECT_INVITE_ANSWER_S,
  QUICK_CONNECT_INVITE_TTL_S,
  type QuickConnectInviteReply,
  type QuickConnectInviteStatus,
  type QuickConnectJoinRefusalCode,
  type QuickConnectJoinReply,
} from "../quickConnect/quickConnectInvite";

/**
 * LA CONNEXION RAPIDE, l'autre sens (capacité `account.quickConnectInvite`, contrat
 * `quickConnect/quickConnectInvite.ts`) : l'appareil connecté montre un code, le téléphone le lit.
 *
 * - `POST /invite`, `/invite/status`, `/invite/cancel` : une session PERSONNELLE, la sienne ;
 * - `POST /join` : le téléphone, sans session. Il ne reçoit rien ici : sa demande attend la confirmation de
 *   l'appareil connecté (`/approve`, `quickConnectAccount.ts`), puis il retire par `/claim`.
 *
 * Ni code, ni témoin, ni preuve ne vont au journal.
 */

const perMinute = (max: number) => ({ rateLimit: { max, timeWindow: "1 minute" } });
const inviteSchema = z.object({ inviteId: z.string().regex(/^[0-9a-f]{32}$/) });
const joinSchema = deviceRequestSchema.extend({ code: z.string().regex(/^[0-9]{6}$/), proof: z.string().regex(B64URL_32).optional() });
const joinRefusal = (error: QuickConnectJoinRefusalCode) => ({ error });

/** Les adresses qu'un téléphone peut joindre : la publique, et celles de la maison si l'ordinateur y est. */
function phoneAddresses(request: FastifyRequest): string[] {
  const home = isPrivateIp(getRealClientIp(request));
  const reachedAt = derivedPrivateUrl({ clientIsPrivate: home, protocol: request.protocol, host: request.host, lanAddress: hostLanAddress() });
  return knownServerAddresses({ home, reachedAt });
}

/** L'invitation que désigne le corps, si c'est la sienne. */
function mine(request: FastifyRequest) {
  const parsed = inviteSchema.safeParse(request.body);
  return parsed.success ? quickConnectInvites.findMine(parsed.data.inviteId, userOf(request).userId) : undefined;
}

export const quickConnectInviteRoutes: FastifyPluginAsync = async (app) => {
  // Un serveur d'avant n'a pas ces routes : 404 `not_available`, et le client n'en montre rien.
  app.addHook("onRequest", capabilityGate("account.quickConnectInvite"));
  const personal = [requirePersonalSession];

  app.post("/invite", { config: perMinute(10), preHandler: personal }, async (request, reply): Promise<QuickConnectInviteReply | FastifyReply> => {
    reply.header("Cache-Control", "no-store");
    const user = userOf(request);
    const features = quickConnectFeatures();
    if (!features.enabled) return reply.status(403).send(refusal("disabled"));
    // Un téléphone reçoit une session de COMPTE : sans elle, l'inviter mènerait à un refus.
    if (!features.account) return reply.status(403).send(refusal("account_sessions_unavailable"));
    if (await isReviewAccount(user.userId).catch(() => false)) return reply.status(403).send(refusal("demo_account"));
    if (overHourlyLimit(user.userId)) return reply.status(429).send(refusal("too_many_requests"));
    const identity = await serverIdentity();
    const invite = quickConnectInvites.open(user.userId);
    if (!invite) return reply.status(429).send(refusal("too_many_requests"));
    request.log.info(`[quick-connect] invitation ouverte — compte ${user.userId}`);
    return {
      inviteId: invite.id,
      code: invite.code,
      pass: invite.pass,
      expiresIn: QUICK_CONNECT_INVITE_TTL_S,
      interval: QUICK_CONNECT_POLL_INTERVAL_S,
      ...identity,
      addresses: phoneAddresses(request),
    };
  });

  // L'ordinateur relève toutes les deux secondes, le temps que son écran reste ouvert.
  app.post("/invite/status", { config: perMinute(120), preHandler: personal }, async (request, reply): Promise<QuickConnectInviteStatus> => {
    reply.header("Cache-Control", "no-store");
    const invite = mine(request);
    if (!invite) return { status: "ended" };
    if (!invite.requestId) return { status: "waiting", interval: QUICK_CONNECT_POLL_INTERVAL_S };
    const asked = quickConnectRequests.findById(invite.requestId);
    // Confirmée, refusée, ou jamais répondue à temps : l'invitation est finie.
    if (asked?.state !== "pending") return { status: "ended" };
    return { status: "asked", interval: QUICK_CONNECT_POLL_INTERVAL_S, request: shownRequest(asked, asked.keyVerified === true, userOf(request)) };
  });

  // L'écran est quitté : le code ne vaut plus rien, et le téléphone qui attendait cesse d'attendre.
  app.post("/invite/cancel", { config: perMinute(60), preHandler: personal }, async (request) => {
    const invite = mine(request);
    if (invite) {
      if (invite.requestId && quickConnectRequests.findById(invite.requestId)?.state === "pending") quickConnectRequests.remove(invite.requestId);
      quickConnectInvites.close(invite.id);
    }
    return { cancelled: true };
  });

  app.post("/join", { config: perMinute(10) }, async (request, reply): Promise<QuickConnectJoinReply | FastifyReply> => {
    reply.header("Cache-Control", "no-store");
    const parsed = joinSchema.safeParse(request.body);
    if (!parsed.success) return reply.status(400).send(joinRefusal("invalid_request"));
    const { code, proof, ...device } = parsed.data;
    const refused = deviceRequestRefusal(device);
    if (refused) return reply.status(refused.status).send(refusal(refused.error));
    const identity = await serverIdentity();
    // D'ici à la prise du code, AUCUNE attente : deux téléphones sur le même code, un seul passe.
    const invite = quickConnectInvites.findByCode(code);
    if (!invite) return reply.status(404).send(joinRefusal("unknown_code"));
    if (invite.requestId) return reply.status(409).send(joinRefusal("already_used"));
    if (proof && !joinProofHolds(invite.pass, { code, ...device }, proof)) {
      // Le code reste bon : seul ce qui est arrivé a été altéré en chemin.
      request.log.warn("[quick-connect] preuve d'invitation fausse : la clé reçue n'est pas celle du téléphone");
      return reply.status(409).send(joinRefusal("key_mismatch"));
    }
    const client = getRealClientIp(request);
    const asked = quickConnectRequests.create({
      ...device,
      origin: isPrivateIp(client) ? "local" : "remote",
      via: "server",
      clientBucket: client,
      invitedBy: invite.userId,
      keyVerified: Boolean(proof),
      ttlSeconds: QUICK_CONNECT_INVITE_ANSWER_S,
    });
    if (!asked) return reply.status(429).send(joinRefusal("too_many_requests"));
    quickConnectInvites.take(invite.id, asked.id, asked.expiresAt);
    request.log.info(`[quick-connect] invitation lue — ${forLog(asked.kind)}, ${forLog(asked.origin)}${proof ? ", par le QR code" : ""}`);
    return { expiresIn: QUICK_CONNECT_INVITE_ANSWER_S, interval: QUICK_CONNECT_POLL_INTERVAL_S, ...identity };
  });
};
