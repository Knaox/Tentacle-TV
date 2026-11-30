import crypto from "crypto";
import { getPrisma } from "../services/db";
import { hashToken, signDeviceToken } from "../services/jwt";
import { provisionOwnJellyfinToken } from "../services/deviceJellyfinToken";
import { connectRefusal } from "../services/accountAccess/connectRefusal";
import { isReviewAccount } from "../services/family/familyConfig";
import type { AccountConnectRefusalBody } from "../accountAccess/accountAccessContract";
import { prepareAccountSession } from "./accountSession";
import { answerRelayCode } from "./relayClient";
import { recordQuickConnectSession } from "./sessionRegistry";
import { knownServerAddresses, quickConnectFeatures, serverIdentity } from "./quickConnectSettings";
import { quickConnectRequests, type Approval, type QuickConnectRequest, type RequestStore } from "./requestStore";
import { quickConnectGrantOf, type QuickConnectRefusalBody, type QuickConnectRefusalCode } from "./quickConnectContract";

/**
 * « CONNECTER » — ce que fait la validation d'une demande par une session
 * PERSONNELLE (la garde est sur la route) :
 *
 * 1. le compte doit pouvoir se connecter (`connectRefusal`, la règle du
 *    jumelage) et n'est pas le compte de démonstration ;
 * 2. la session est PRÉPARÉE, jamais remise : une TV → un jeton d'appareil
 *    signé (l'appareil naît quand elle vient le chercher, comme au jumelage) ;
 *    un téléphone, un ordinateur → le Quick Connect de Jellyfin approuvé avec
 *    le jeton de celui qui valide (`accountSession.ts`) ;
 * 3. par le relais : nos adresses lui sont données — et rien d'autre — AVANT
 *    que la demande ne passe à « validée » ;
 * 4. l'appareil retire sa session par `/claim`, avec son secret.
 */

export interface Approver {
  userId: string;
  username: string;
  isAdmin: boolean;
  /** Le jeton Jellyfin de sa session personnelle. */
  token: string;
  /** L'adresse locale par laquelle il nous joint, s'il est à la maison. */
  localUrl: string | null;
}

export type ApproveOutcome =
  | { ok: true; deviceName: string }
  | { ok: false; status: number; body: QuickConnectRefusalBody | AccountConnectRefusalBody };

const refuse = (status: number, error: QuickConnectRefusalCode): ApproveOutcome => ({ ok: false, status, body: { error } });

/** La session d'une TV : préparée à la validation, l'appareil créé au retrait. */
async function prepareDeviceApproval(request: QuickConnectRequest, approver: Approver): Promise<Approval> {
  const token = await signDeviceToken({
    userId: approver.userId,
    username: approver.username,
    isAdmin: approver.isAdmin,
    deviceId: crypto.randomUUID(),
  });
  const name = request.deviceName || "TV";
  return {
    userId: approver.userId,
    username: approver.username,
    async deliver() {
      await getPrisma().pairedDevice.create({
        data: { name, jellyfinUserId: approver.userId, username: approver.username, tokenHash: hashToken(token) },
      });
      // Son propre jeton Jellyfin, jamais celui de qui valide (`deviceJellyfinToken.ts`).
      provisionOwnJellyfinToken(token, { jellyfinUserId: approver.userId, name });
      return { session: "device", token, user: { id: approver.userId, name: approver.username } };
    },
    // Rien à défaire : sans ligne de jumelage, ce jeton ne vaut rien.
    async discard() {},
  };
}

async function prepareAccountApproval(request: QuickConnectRequest, approver: Approver): Promise<Approval | ApproveOutcome> {
  const outcome = await prepareAccountSession({
    approverToken: approver.token,
    username: approver.username,
    deviceName: request.deviceName || "Tentacle TV",
    client: request.client,
    deviceId: request.deviceId,
    version: request.version,
  });
  if (!outcome.ok) {
    if (outcome.reason === "disabled") return refuse(403, "account_sessions_unavailable");
    if (outcome.reason === "unreachable") return refuse(502, "jellyfin_unreachable");
    // Jellyfin refuse ce compte : la règle commune dit pourquoi, quand elle le sait.
    const refusal = await connectRefusal(approver.userId).catch(() => null);
    return refusal ? { ok: false, status: 403, body: refusal } : refuse(403, "account_sessions_unavailable");
  }
  const { prepared } = outcome;
  return {
    userId: approver.userId,
    username: approver.username,
    async deliver() {
      const session = await prepared.redeem();
      if (!session) throw new Error("jeton Jellyfin non retiré");
      await recordQuickConnectSession({
        jellyfinUserId: approver.userId,
        username: approver.username,
        deviceName: request.deviceName,
        kind: request.kind,
        origin: request.origin,
        jellyfinDeviceId: prepared.jellyfinDeviceId,
        accessToken: session.AccessToken,
      });
      return session;
    },
    discard: () => prepared.discard(),
  };
}

export async function approveRequest(
  request: QuickConnectRequest,
  approver: Approver,
  store: RequestStore = quickConnectRequests,
): Promise<ApproveOutcome> {
  if (request.state !== "pending") return refuse(409, "already_approved");
  const features = quickConnectFeatures();
  if (!features.enabled) return refuse(403, "disabled");
  if (await isReviewAccount(approver.userId).catch(() => false)) return refuse(403, "demo_account");
  // Sessions simultanées, compte désactivé, hors plage : la règle de Jellyfin, comme au jumelage.
  const refusal = await connectRefusal(approver.userId);
  if (refusal) return { ok: false, status: 403, body: refusal };

  const grant = quickConnectGrantOf(request.kind);
  if (grant === "account" && !features.account) return refuse(403, "account_sessions_unavailable");

  // Par le relais : sans adresse qu'un appareil puisse joindre, inutile de rien préparer.
  let addresses: string[] = [];
  if (request.via === "relay") {
    if (!features.relay) return refuse(403, "relay_unavailable");
    addresses = knownServerAddresses({ home: request.origin === "local", reachedAt: approver.localUrl });
    if (addresses.length === 0) return refuse(409, "no_address");
  }

  const prepared = grant === "account" ? await prepareAccountApproval(request, approver) : await prepareDeviceApproval(request, approver);
  if ("ok" in prepared) return prepared;

  if (request.via === "relay") {
    const { serverId } = await serverIdentity();
    const answered = await answerRelayCode({ code: request.code, answerKey: request.relayAnswerKey ?? "", serverId, addresses });
    if (!answered) {
      await prepared.discard().catch(() => undefined);
      return refuse(502, "relay_unavailable");
    }
  }
  // Entre-temps la demande a pu expirer ou être validée ailleurs : rien n'est gardé.
  if (!store.approve(request.id, prepared)) {
    await prepared.discard().catch(() => undefined);
    return refuse(409, "expired");
  }
  console.log(`[quick-connect] validée — compte ${approver.userId}, ${request.kind}, ${request.origin}, par ${request.via === "relay" ? "le relais" : "le serveur"}`);
  return { ok: true, deviceName: request.deviceName };
}
