import { QUICK_CONNECT_PATHS, buildQuickConnectAppLink } from "@tentacle-tv/shared";
import type { PairingCall, PairingReply } from "../passwordPairing";

/**
 * LA CONNEXION RAPIDE, côté téléviseur (contrat : `shared/quickConnect/quickConnectContract.ts`) — les deux appels
 * qu'une TV fait à SON serveur, et ce que leurs réponses veulent dire. Module pur : le transport est donné.
 *
 * 1. `initiate` : la TV dépose l'EMPREINTE de son secret, le serveur rend le code à six chiffres ;
 * 2. `claim` : elle relève avec le secret, dans le corps ; validée, sa session d'appareil lui est remise une fois.
 *
 * Aucune clé publique n'est donnée : la session arrive en clair dans la réponse du serveur, comme celle du jumelage et
 * du mot de passe. Le pli scellé viendra avec le moteur (`core/…/session/rapid`), qui l'a déjà.
 */

/** Ce que la TV tire pour une demande : le secret ne sort que vers `claim`, l'empreinte part à la demande. */
export interface QuickConnectSecret {
  secret: string;
  /** base64url(SHA-256(secret)). */
  verifier: string;
}

export interface QuickConnectAccount {
  token: string;
  user: { id: string; name: string };
}

export type QuickConnectStarted =
  | { ok: true; code: string; expiresInS: number; intervalS: number; link: string }
  /** `unsupported` : ce serveur ne la fait pas (absente, coupée, débit dépassé) — le jumelage prend la place ;
   *  `failed` : pas de réponse, ou une panne — la même demande peut se refaire. */
  | { ok: false; reason: "unsupported" | "failed" };

export type QuickConnectClaimed =
  | { kind: "pending"; intervalS: number | null }
  | { kind: "denied" }
  | { kind: "expired" }
  | { kind: "approved"; account: QuickConnectAccount }
  /** Validée, mais illisible : la session ne se remet qu'une fois, il faut un autre code. */
  | { kind: "broken" }
  /** Pas de réponse lisible : on redemande. */
  | { kind: "unanswered" };

const DEFAULT_TTL_S = 300;
const DEFAULT_INTERVAL_S = 2;

export const jsonPost = (body: unknown) => ({
  method: "POST" as const,
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify(body),
});

/** Un transport qui lève compte comme un réseau coupé : jamais d'exception ici. */
export const answered = (call: PairingCall, path: string, body: unknown): Promise<PairingReply> =>
  call(path, jsonPost(body)).catch((): PairingReply => ({ status: null, failure: "network" }));

export const fieldsOf = (body: unknown): Record<string, unknown> =>
  body !== null && typeof body === "object" ? (body as Record<string, unknown>) : {};

const textOf = (value: unknown): string | null => (typeof value === "string" && value.length > 0 ? value : null);

const secondsOf = (value: unknown, fallback: number, max: number): number =>
  typeof value === "number" && value > 0 ? Math.min(value, max) : fallback;

export async function startQuickConnect(
  device: { deviceName: string; verifier: string },
  call: PairingCall,
): Promise<QuickConnectStarted> {
  const reply = await answered(call, QUICK_CONNECT_PATHS.initiate, { kind: "tv", ...device });
  if (reply.status === null || reply.status >= 500) return { ok: false, reason: "failed" };
  if (reply.status !== 200) return { ok: false, reason: "unsupported" };
  const { code, expiresIn, interval, serverId } = fieldsOf(reply.body);
  if (typeof code !== "string" || !/^[0-9]{6}$/.test(code)) return { ok: false, reason: "unsupported" };
  return {
    ok: true,
    code,
    expiresInS: secondsOf(expiresIn, DEFAULT_TTL_S, DEFAULT_TTL_S),
    intervalS: secondsOf(interval, DEFAULT_INTERVAL_S, 30),
    link: buildQuickConnectAppLink({ code, serverId: textOf(serverId) ?? undefined }),
  };
}

/** La session d'appareil remise ; `null` : autre chose qu'une session de TV. */
function readAccount(delivered: unknown): QuickConnectAccount | null {
  const { session, token, user } = fieldsOf(delivered);
  const { id, name } = fieldsOf(user);
  const [deviceToken, userId, userName] = [textOf(token), textOf(id), textOf(name)];
  return session === "device" && deviceToken && userId && userName ? { token: deviceToken, user: { id: userId, name: userName } } : null;
}

export async function claimQuickConnect(secret: string, call: PairingCall): Promise<QuickConnectClaimed> {
  const reply = await answered(call, QUICK_CONNECT_PATHS.claim, { secret });
  if (reply.status !== 200) return { kind: "unanswered" };
  const { status, interval, delivered } = fieldsOf(reply.body);
  switch (status) {
    case "pending":
      return { kind: "pending", intervalS: typeof interval === "number" && interval > 0 ? Math.min(interval, 30) : null };
    case "denied":
      return { kind: "denied" };
    case "expired":
      return { kind: "expired" };
    case "approved": {
      const account = readAccount(delivered);
      return account ? { kind: "approved", account } : { kind: "broken" };
    }
    default:
      return { kind: "unanswered" };
  }
}
