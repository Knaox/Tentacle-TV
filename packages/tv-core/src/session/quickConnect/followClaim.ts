import type { PairingCall } from "../passwordPairing";
import { claimQuickConnect, type QuickConnectAccount } from "./deviceSession";

/**
 * LE RELEVÉ d'une demande de connexion rapide, jusqu'à son issue. L'attente et l'horloge sont données : ni minuteur
 * caché ni date lue ici.
 */

/** Attend `seconds` ; faux : l'écran est parti, ou un autre code a pris la place — on s'arrête là. */
export type Pause = (seconds: number) => Promise<boolean>;

export type QuickConnectOutcome =
  | { kind: "approved"; account: QuickConnectAccount }
  | { kind: "denied" }
  | { kind: "expired" }
  | { kind: "failed" }
  /** Abandonnée d'ici : rien à montrer. */
  | { kind: "dropped" };

export interface ClaimFollowUp {
  secret: string;
  intervalS: number;
  /** Au-delà, la demande est tenue pour expirée, même si le serveur s'est tu. */
  deadlineMs: number;
  call: PairingCall;
  pause: Pause;
  now: () => number;
}

/** Une panne passagère ne compte pas : le relevé suivant redemande. */
export async function followClaim({ secret, intervalS, deadlineMs, call, pause, now }: ClaimFollowUp): Promise<QuickConnectOutcome> {
  let waitS = intervalS;
  while (now() < deadlineMs) {
    if (!(await pause(waitS))) return { kind: "dropped" };
    const claimed = await claimQuickConnect(secret, call);
    switch (claimed.kind) {
      case "approved":
      case "denied":
      case "expired":
        return claimed;
      case "broken":
        return { kind: "failed" };
      case "pending":
        waitS = claimed.intervalS ?? waitS;
        break;
      case "unanswered":
        break;
    }
  }
  return { kind: "expired" };
}
