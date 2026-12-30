import { buildQuickConnectAppLink, parseQuickConnectCode, trimTrailingSlashes } from "@tentacle-tv/shared";
import type { PairingCall } from "../passwordPairing";
import { answered, fieldsOf, type QuickConnectSecret } from "./deviceSession";
import { followClaim, type Pause, type QuickConnectOutcome } from "./followClaim";

/**
 * LA CONNEXION RAPIDE PAR LE RELAIS (sa version 2) — pour une TV qui ne connaît pas encore son serveur. Un annuaire :
 * il donne un code de huit signes, puis, une fois la TV autorisée, les ADRESSES du serveur de qui a dit oui. La session
 * se retire ensuite chez ce serveur, avec un secret que le relais n'a jamais vu.
 *
 * La TV tire donc DEUX secrets : celui du retrait et la clé de relève. Le relais n'en reçoit que les empreintes.
 *
 * Un relais sans version 2 répond 404 : la TV garde alors son code de jumelage, sans un mot.
 */

const CREATE_PATH = "/v2/requests";
const POLL_PATH = "/v2/requests/poll";
const DEFAULT_TTL_S = 300;
const POLL_INTERVAL_S = 2;
/** Le temps laissé pour retirer une session autorisée (`QUICK_CONNECT_CLAIM_WINDOW_S`). */
const CLAIM_WINDOW_S = 120;
const MAX_ADDRESSES = 4;

export interface RelayRequest {
  code: string;
  expiresInS: number;
  link: string;
}

/** `null` : ce relais ne la fait pas, ou ne répond pas. */
export async function startRelayRequest(
  device: { deviceName: string; claim: QuickConnectSecret; poll: QuickConnectSecret },
  relay: PairingCall,
): Promise<RelayRequest | null> {
  const reply = await answered(relay, CREATE_PATH, {
    kind: "tv",
    deviceName: device.deviceName,
    verifier: device.claim.verifier,
    pollVerifier: device.poll.verifier,
  });
  if (reply.status !== 200) return null;
  const { code, expiresIn } = fieldsOf(reply.body);
  if (typeof code !== "string" || parseQuickConnectCode(code)?.via !== "relay") return null;
  const expiresInS = typeof expiresIn === "number" && expiresIn > 0 ? Math.min(expiresIn, DEFAULT_TTL_S) : DEFAULT_TTL_S;
  return { code, expiresInS, link: buildQuickConnectAppLink({ code }) };
}

export interface RelayFollowUp {
  request: RelayRequest;
  claim: QuickConnectSecret;
  poll: QuickConnectSecret;
  deadlineMs: number;
  relay: PairingCall;
  /** Le `serverId` qu'annonce le serveur à cette adresse ; `null` : personne, ou pas un serveur Tentacle. */
  serverIdAt: (address: string) => Promise<string | null>;
  callTo: (address: string) => PairingCall;
  pause: Pause;
  now: () => number;
}

export type RelayOutcome = QuickConnectOutcome & { serverUrl?: string };

/** Ce que le relais a déposé pour nous : le serveur annoncé et ses adresses. */
function readAnswer(body: unknown): { serverId: string; addresses: string[] } | null {
  const { status, serverId, addresses } = fieldsOf(body);
  if (status !== "answered" || typeof serverId !== "string" || !serverId || !Array.isArray(addresses)) return null;
  const http = addresses.filter((address): address is string => typeof address === "string" && /^https?:\/\//.test(address));
  return { serverId, addresses: http.slice(0, MAX_ADDRESSES).map(trimTrailingSlashes) };
}

/** Relève le relais jusqu'aux adresses, puis retire la session à la première où CE serveur répond. */
export async function followRelayRequest(input: RelayFollowUp): Promise<RelayOutcome> {
  const { request, claim, poll, deadlineMs, relay, serverIdAt, callTo, pause, now } = input;
  while (now() < deadlineMs) {
    if (!(await pause(POLL_INTERVAL_S))) return { kind: "dropped" };
    const reply = await answered(relay, POLL_PATH, { code: request.code, pollKey: poll.secret });
    if (reply.status === 404) return { kind: "expired" };
    const answer = reply.status === 200 ? readAnswer(reply.body) : null;
    if (!answer) continue;
    for (const address of answer.addresses) {
      if ((await serverIdAt(address)) !== answer.serverId) continue;
      const outcome = await followClaim({
        secret: claim.secret,
        intervalS: 1,
        deadlineMs: now() + CLAIM_WINDOW_S * 1000,
        call: callTo(address),
        pause,
        now,
      });
      return { ...outcome, serverUrl: address };
    }
    return { kind: "failed" };
  }
  return { kind: "expired" };
}
