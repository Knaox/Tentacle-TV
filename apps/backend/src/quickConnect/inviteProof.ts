import crypto from "crypto";
import { quickConnectJoinProofMessage, type QuickConnectJoinRequest } from "./quickConnectInvite";

/**
 * La PREUVE d'un QR code lu (`quickConnectInvite.ts`) : le téléphone signe sa demande avec le témoin que seul
 * l'écran montre. Un intrus entre le téléphone et ce serveur peut remplacer la clé, pas refaire la preuve.
 */

type Signed = Pick<QuickConnectJoinRequest, "code" | "verifier" | "key">;

export function joinProof(pass: string, join: Signed): string {
  return crypto.createHmac("sha256", pass).update(quickConnectJoinProofMessage(join), "utf8").digest("base64url");
}

export function joinProofHolds(pass: string, join: Signed, proof: string): boolean {
  const expected = Buffer.from(joinProof(pass, join), "utf8");
  const given = Buffer.from(proof, "utf8");
  return expected.length === given.length && crypto.timingSafeEqual(expected, given);
}
