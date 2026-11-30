import crypto from "crypto";
import { getJellyfinUrl } from "../services/configStore";
import { jellyfinAuthHeaders } from "../services/jellyfinAuth";
import { buildAuthHeader, deviceIdForOpaque } from "../services/jellyfinIdentity";
import { cleanupJellyfinDevice, noteJellyfinDevice, settleJellyfinDevice } from "../services/jellyfinDeviceCleanup";
import { noteJellyfinQuickConnect } from "./quickConnectSettings";
import type { QuickConnectAccountSession } from "./quickConnectContract";

/**
 * LA SESSION DE COMPTE d'une connexion rapide : un jeton Jellyfin frappé pour
 * le NOUVEL appareil, par le Quick Connect de Jellyfin approuvé avec le jeton
 * de CELUI QUI VALIDE (jamais la clé d'administration : Jellyfin applique
 * lui-même « chacun valide pour soi »).
 *
 * 1. `POST /QuickConnect/Initiate` au nom du nouvel appareil → code et secret ;
 * 2. `POST /QuickConnect/Authorize?code=…` avec le jeton de l'approbateur —
 *    Jellyfin crée là le jeton, pour ce compte et cet appareil ;
 * 3. au RETRAIT seulement : `POST /Users/AuthenticateWithQuickConnect`.
 *
 * Entre 2 et 3 ce serveur ne tient que le secret de Jellyfin, en mémoire :
 * jamais un jeton au repos. L'appareil frappé est inscrit au journal de ménage
 * AVANT (`jellyfinDeviceCleanup.ts`) : non retiré, ou serveur planté entre-temps,
 * il disparaît de Jellyfin.
 *
 * L'identifiant d'appareil est celui que `/api/auth/login` dériverait pour ce
 * même appareil : un mot de passe tapé plus tard retombe sur la même session.
 */

const TIMEOUT_MS = 5_000;

export interface AccountSessionInput {
  /** Le jeton Jellyfin de la session PERSONNELLE qui valide. */
  approverToken: string;
  username: string;
  deviceName: string;
  client?: string;
  deviceId?: string;
  version?: string;
}

export interface PreparedAccountSession {
  jellyfinDeviceId: string;
  /** Retire le jeton chez Jellyfin ; `null` : il n'y est plus (expiré, Jellyfin muet). */
  redeem(): Promise<QuickConnectAccountSession | null>;
  /** L'appareil n'est pas venu : l'appareil frappé disparaît de Jellyfin. */
  discard(): Promise<void>;
}

export type PrepareOutcome =
  | { ok: true; prepared: PreparedAccountSession }
  /** `disabled` : Quick Connect est coupé sur Jellyfin ; `refused` : Jellyfin refuse ce compte. */
  | { ok: false; reason: "disabled" | "refused" | "unreachable" };

interface Step {
  status: number | null;
  json: unknown;
}

async function call(url: string, init: RequestInit): Promise<Step> {
  try {
    const res = await fetch(url, { ...init, signal: AbortSignal.timeout(TIMEOUT_MS) });
    return { status: res.status, json: res.ok ? await res.json().catch(() => null) : null };
  } catch {
    return { status: null, json: null };
  }
}

export async function prepareAccountSession(input: AccountSessionInput): Promise<PrepareOutcome> {
  const base = getJellyfinUrl();
  if (!base) return { ok: false, reason: "unreachable" };
  // Sans identifiant donné par l'appareil : un discriminant propre à cette tentative.
  const discriminant = input.deviceId ?? `quick-connect:${crypto.randomBytes(8).toString("hex")}`;
  const jellyfinDeviceId = await deviceIdForOpaque("web", discriminant, input.username);
  const identity = buildAuthHeader({ client: input.client, device: input.deviceName, deviceId: jellyfinDeviceId, version: input.version });

  const initiate = await call(`${base}/QuickConnect/Initiate`, { method: "POST", headers: { Authorization: identity } });
  const request = initiate.json as { Secret?: unknown; Code?: unknown } | null;
  if (initiate.status !== 200 || typeof request?.Secret !== "string" || typeof request.Code !== "string") {
    // Jellyfin répond 401 « Quick connect is disabled » quand il est coupé.
    if (initiate.status === 401) noteJellyfinQuickConnect(false);
    return { ok: false, reason: initiate.status === 401 ? "disabled" : initiate.status === null || initiate.status >= 500 ? "unreachable" : "refused" };
  }
  const secret = request.Secret;

  // Le journal d'abord : aucune ligne de jumelage ne porte cette marque, l'appareil
  // sera donc supprimé de Jellyfin s'il n'est jamais soldé.
  await noteJellyfinDevice(jellyfinDeviceId, `quick-connect:${crypto.randomBytes(16).toString("hex")}`, "minting");
  const discard = async () => {
    await cleanupJellyfinDevice(jellyfinDeviceId).catch(() => false);
  };

  const query = new URLSearchParams({ code: request.Code });
  const authorize = await call(`${base}/QuickConnect/Authorize?${query.toString()}`, {
    method: "POST",
    headers: jellyfinAuthHeaders(input.approverToken),
  });
  if (authorize.status !== 200 || authorize.json !== true) {
    await discard();
    if (authorize.status === null || authorize.status >= 500) return { ok: false, reason: "unreachable" };
    return { ok: false, reason: "refused" };
  }

  return {
    ok: true,
    prepared: {
      jellyfinDeviceId,
      discard,
      async redeem() {
        const auth = await call(`${base}/Users/AuthenticateWithQuickConnect`, {
          method: "POST",
          headers: { Authorization: identity, "Content-Type": "application/json" },
          body: JSON.stringify({ Secret: secret }),
        });
        const result = auth.json as { AccessToken?: unknown; User?: unknown; ServerId?: unknown } | null;
        if (auth.status !== 200 || typeof result?.AccessToken !== "string" || !result.AccessToken) {
          await discard();
          return null;
        }
        // Soldé AVANT de rendre la session : le balayage ne doit jamais emporter une session vivante.
        await settleJellyfinDevice(jellyfinDeviceId).catch(() => undefined);
        return {
          session: "account",
          AccessToken: result.AccessToken,
          User: result.User ?? null,
          ServerId: typeof result.ServerId === "string" ? result.ServerId : undefined,
          DeviceId: jellyfinDeviceId,
        };
      },
    },
  };
}
