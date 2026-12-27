/**
 * SE CONNECTER PAR UN CODE, côté appareil neuf : où l'on en est. Deux sens — lire le code d'un appareil connecté, ou en
 * montrer un — et une seule issue, dite par le moteur (`rapid/state`). Rien n'est jugé ici. Module PUR.
 */
import type { RapidCode } from "@tentacle-tv/core/generated/RapidCode";
import type { RapidJoined } from "@tentacle-tv/core/generated/RapidJoined";
import type { RapidState } from "@tentacle-tv/core/generated/RapidState";

/** Ce qui n'a pas abouti : un refus du moteur, l'issue d'une demande, ou un QR code qui n'est pas pour ici. */
export type Said = { refusal: string } | { state: Exclude<RapidState, "approved"> } | { notice: "request" | "unknown" };

export type JoinStep =
  /** On vise, ou on tape ; `said` : pourquoi la dernière fois n'a pas abouti. */
  | { kind: "reading"; said: Said | null }
  /**
   * Un lien venu du système nous invite : n'importe quelle page web peut en ouvrir un. On montre OÙ il connecterait, et
   * rien ne part sans un appui. Viser dans l'app vaut accord ; ouvrir un lien, non.
   */
  | { kind: "invited"; link: string; serverUrls: string[] }
  | { kind: "joining" }
  /** Le code est lu : l'autre appareil doit confirmer. `until` : à quelle heure il sera trop tard. */
  | { kind: "waiting"; joined: RapidJoined; until: number }
  | { kind: "asking" }
  | { kind: "showing"; code: RapidCode; until: number }
  /** Le code montré ne vaut plus rien. */
  | { kind: "over"; said: Said }
  /** Validé : la session s'ouvre, la garde de l'app mène à l'accueil. */
  | { kind: "opening" };

export type JoinEvent =
  | { type: "read" | "join" | "ask" }
  | { type: "invited"; link: string; serverUrls: string[] }
  | { type: "refused"; said: Said }
  | { type: "joined"; joined: RapidJoined; now: number }
  | { type: "shown"; code: RapidCode; now: number }
  | { type: "state"; state: RapidState };

export const READING: JoinStep = { kind: "reading", said: null };

const until = (now: number, seconds: number) => now + seconds * 1_000;

export function joinStep(step: JoinStep, event: JoinEvent): JoinStep {
  // Validé, c'est fini : plus rien ne ramène au viseur, l'écran s'en va.
  if (step.kind === "opening") return step;
  switch (event.type) {
    case "read":
      return READING;
    case "invited":
      return { kind: "invited", link: event.link, serverUrls: event.serverUrls };
    case "join":
      return { kind: "joining" };
    case "ask":
      return { kind: "asking" };
    case "joined":
      return step.kind === "joining" ? { kind: "waiting", joined: event.joined, until: until(event.now, event.joined.expiresIn) } : step;
    case "shown":
      return step.kind === "asking" ? { kind: "showing", code: event.code, until: until(event.now, event.code.expiresIn) } : step;
    case "refused":
      return step.kind === "asking" ? { kind: "over", said: event.said } : { kind: "reading", said: event.said };
    case "state": {
      const { state } = event;
      if (state === "approved") return { kind: "opening" };
      if (step.kind === "waiting" || step.kind === "joining") return { kind: "reading", said: { state } };
      return step.kind === "showing" || step.kind === "asking" ? { kind: "over", said: { state } } : step;
    }
  }
}
