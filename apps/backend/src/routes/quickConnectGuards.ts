import type { FastifyReply, FastifyRequest } from "fastify";
import { requireAuth, type JellyfinUser } from "../middleware/auth";
import type { QuickConnectRequest } from "../quickConnect/requestStore";
import { quickConnectGrantOf, type QuickConnectLookupReply, type QuickConnectRefusalCode } from "../quickConnect/quickConnectContract";

/**
 * Ce que partagent les routes de l'appareil DÉJÀ CONNECTÉ (`quickConnectAccount.ts`, `quickConnectInvite.ts`) :
 * une session PERSONNELLE et elle seule, le compteur de gestes du compte, et la demande telle qu'on la montre
 * à qui va la confirmer.
 */

export const refusal = (error: QuickConnectRefusalCode) => ({ error });
export const userOf = (request: FastifyRequest) => (request as unknown as { user: JellyfinUser }).user;

/** Ni une TV jumelée, ni une session de profil, ni « voir en tant que » — quoi que montre l'interface. */
export async function requirePersonalSession(request: FastifyRequest, reply: FastifyReply) {
  await requireAuth(request, reply);
  if (reply.sent) return;
  if (userOf(request)?.session !== "personal") return reply.status(403).send(refusal("personal_session_required"));
}

/** 30 gestes par heure et par compte, en plus de la limite par adresse des routes. */
const HOURLY_MAX = 30;
const gestures = new Map<string, number[]>();
export function overHourlyLimit(userId: string, now: number = Date.now()): boolean {
  const recent = (gestures.get(userId) ?? []).filter((at) => now - at < 3_600_000);
  recent.push(now);
  gestures.set(userId, recent);
  if (gestures.size > 2_000) for (const [key, times] of gestures) if (times.every((at) => now - at >= 3_600_000)) gestures.delete(key);
  return recent.length > HOURLY_MAX;
}

/** Ce qu'on s'apprête à valider : l'appareil, d'où il vient, ce qu'il recevra. */
export function shownRequest(request: QuickConnectRequest, keyVerified: boolean, user: JellyfinUser): QuickConnectLookupReply {
  return {
    requestId: request.id,
    kind: request.kind,
    deviceName: request.deviceName,
    grants: quickConnectGrantOf(request.kind),
    origin: request.origin,
    via: request.via,
    keyVerified,
    administrator: user.isAdmin,
  };
}

/** Une demande née d'une invitation n'existe que pour le compte qui a invité. */
export const reachableBy = (request: QuickConnectRequest, userId: string): boolean => !request.invitedBy || request.invitedBy === userId;
