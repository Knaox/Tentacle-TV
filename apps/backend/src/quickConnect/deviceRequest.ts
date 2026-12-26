import { z } from "zod";
import { quickConnectFeatures } from "./quickConnectSettings";
import { B64URL_32 } from "./requestStore";
import { sealFor } from "./sealing";
import { QUICK_CONNECT_KINDS, quickConnectGrantOf, type QuickConnectRefusalCode } from "./quickConnectContract";

/**
 * Ce que TOUT nouvel appareil dépose, qu'il affiche son code (`/initiate`) ou qu'il lise celui d'un appareil
 * connecté (`/join`) : qui il est, l'empreinte de son secret, sa clé publique. La forme et ses refus, une fois.
 */

const text = (max: number) => z.string().trim().min(1).max(max);

export const deviceRequestSchema = z.object({
  kind: z.enum(QUICK_CONNECT_KINDS),
  deviceName: text(64),
  client: text(64).optional(),
  // La valeur finit dans un en-tête HTTP (cf. `auth.ts`).
  deviceId: z.string().regex(/^[A-Za-z0-9_-]{1,64}$/).optional(),
  version: text(32).optional(),
  verifier: z.string().regex(B64URL_32),
  key: z.string().regex(B64URL_32).optional(),
});

export type DeviceRequest = z.infer<typeof deviceRequestSchema>;

/** Ce qui empêche cette demande, avant de la garder ; rien : elle est recevable. */
export function deviceRequestRefusal(body: DeviceRequest): { status: number; error: QuickConnectRefusalCode } | null {
  // Une clé que X25519 refuserait est écartée ici, pas au moment de sceller la session.
  if (body.key && !sealFor(body.key, Buffer.alloc(1))) return { status: 400, error: "invalid_request" };
  const features = quickConnectFeatures();
  if (!features.enabled) return { status: 403, error: "disabled" };
  if (quickConnectGrantOf(body.kind) === "account" && !features.account) return { status: 403, error: "account_sessions_unavailable" };
  return null;
}
