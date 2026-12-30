import type { PairingCall } from "../passwordPairing";
import type { CodeEvent } from "./codeDisplay";
import { startQuickConnect, type QuickConnectAccount, type QuickConnectSecret } from "./deviceSession";
import { followClaim, type Pause } from "./followClaim";

/**
 * LA CONNEXION RAPIDE D'UN SERVEUR CONNU, d'un bout à l'autre : un secret tiré, un code affiché, son issue. Refusée
 * depuis le téléphone, elle recommence seule avec un code neuf ; expirée ou en panne, elle attend un appui.
 */

export interface ServerCodeRun {
  deviceName: string;
  /** `null` : cet appareil ne sait pas tirer un secret — il garde le jumelage. */
  drawSecret: () => QuickConnectSecret | null;
  call: PairingCall;
  pause: Pause;
  now: () => number;
  emit: (event: CodeEvent) => void;
}

export type ServerCodeEnd =
  | { kind: "approved"; account: QuickConnectAccount }
  /** Ce serveur ne la fait pas : le code de jumelage prend la place. */
  | { kind: "unsupported" }
  /** L'écran dit où on en est ; la suite est un appui, ou l'écran est parti. */
  | { kind: "stopped" };

/** Après l'expiration affichée, le temps de retirer une session autorisée à la dernière seconde. */
const LAST_CLAIM_S = 6;

export async function runServerCode({ deviceName, drawSecret, call, pause, now, emit }: ServerCodeRun): Promise<ServerCodeEnd> {
  for (;;) {
    const drawn = drawSecret();
    if (!drawn) return { kind: "unsupported" };
    const started = await startQuickConnect({ deviceName, verifier: drawn.verifier }, call);
    if (!started.ok) {
      if (started.reason === "unsupported") return { kind: "unsupported" };
      emit({ type: "failed" });
      return { kind: "stopped" };
    }
    emit({ type: "shown", code: started.code, link: started.link, lifetimeS: started.expiresInS });
    const outcome = await followClaim({
      secret: drawn.secret,
      intervalS: started.intervalS,
      deadlineMs: now() + (started.expiresInS + LAST_CLAIM_S) * 1000,
      call,
      pause,
      now,
    });
    if (outcome.kind === "approved") return outcome;
    if (outcome.kind === "dropped") return { kind: "stopped" };
    if (outcome.kind !== "denied") {
      emit({ type: outcome.kind === "expired" ? "elapsed" : "failed" });
      return { kind: "stopped" };
    }
    emit({ type: "denied" });
  }
}
