import { B64URL_32 } from "./requestStore";
import { QUICK_CONNECT_KINDS, type QuickConnectKind } from "./quickConnectContract";

/**
 * Le RELAIS, version 2, vu du serveur (`relay/src/v2/`) — un ANNUAIRE : il
 * met en rapport le code qu'affiche un appareil sans serveur et l'adresse de
 * ce serveur. Aucun jeton, aucun nom de compte n'y passe : la session se
 * retire directement ici.
 *
 * - `resolve` : ce que l'appareil a déposé pour ce code (l'empreinte de son
 *   secret, sa sorte, son nom, sa clé) ; le PREMIER serveur qui résout reçoit
 *   `answerKey`, la seule clé qui permet de répondre ;
 * - `answer` : nos adresses, que l'appareil relèvera.
 *
 * Les corps sont du JSON en `POST` : ni code ni clé dans une adresse.
 */

const RELAY_URL = (process.env.PAIRING_RELAY_URL || "https://pair.tentacletv.app").replace(/\/$/, "");
const TIMEOUT_MS = 8_000;

export interface RelayRequest {
  verifier: string;
  kind: QuickConnectKind;
  deviceName: string;
  key?: string;
  /** L'appareil sort par la même box que ce serveur : il est à la maison. */
  sameNetwork: boolean;
  answerKey: string;
}

export type RelayResolve =
  | { ok: true; request: RelayRequest }
  /** `unknown` : code inconnu, expiré, ou déjà résolu par un autre serveur. */
  | { ok: false; reason: "unknown" | "unavailable" };

async function post(path: string, body: unknown): Promise<{ status: number | null; json: unknown }> {
  try {
    const res = await fetch(`${RELAY_URL}${path}`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
      signal: AbortSignal.timeout(TIMEOUT_MS),
    });
    return { status: res.status, json: await res.json().catch(() => null) };
  } catch {
    return { status: null, json: null };
  }
}

/** Lit la réponse de `resolve` sans rien croire de sa forme. */
export function readRelayRequest(json: unknown): RelayRequest | null {
  const data = json as Record<string, unknown> | null;
  if (!data || typeof data !== "object") return null;
  const { verifier, kind, deviceName, key, sameNetwork, answerKey } = data;
  if (typeof verifier !== "string" || !B64URL_32.test(verifier)) return null;
  if (typeof kind !== "string" || !(QUICK_CONNECT_KINDS as readonly string[]).includes(kind)) return null;
  if (typeof answerKey !== "string" || answerKey.length < 16 || answerKey.length > 128) return null;
  return {
    verifier,
    kind: kind as QuickConnectKind,
    deviceName: typeof deviceName === "string" && deviceName.trim() ? deviceName.trim().slice(0, 64) : "",
    key: typeof key === "string" && B64URL_32.test(key) ? key : undefined,
    sameNetwork: sameNetwork === true,
    answerKey,
  };
}

export async function resolveRelayCode(code: string): Promise<RelayResolve> {
  const reply = await post("/v2/requests/resolve", { code });
  const request = reply.status === 200 ? readRelayRequest(reply.json) : null;
  if (request) return { ok: true, request };
  // Le relais dit lui-même « code inconnu » (404) ou « déjà résolu » (409) ; tout le reste — muet,
  // débit dépassé, relais d'avant sans `/v2` — est une panne du relais, pas une faute de l'utilisateur.
  const error = (reply.json as { error?: unknown } | null)?.error;
  const unknown = (reply.status === 404 && error === "unknown_code") || reply.status === 409;
  return { ok: false, reason: unknown ? "unknown" : "unavailable" };
}

/** Dépose nos adresses pour l'appareil ; `false` : le relais ne les a pas prises. */
export async function answerRelayCode(input: { code: string; answerKey: string; serverId: string; addresses: string[] }): Promise<boolean> {
  const reply = await post("/v2/requests/answer", input);
  return reply.status === 200;
}
