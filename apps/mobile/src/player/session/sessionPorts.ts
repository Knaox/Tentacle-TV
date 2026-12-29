import type { CoreDoor, Intent } from "@tentacle-tv/core";
import type { PlayerExit } from "@tentacle-tv/core/generated/PlayerExit";
import type { PlayerOrder } from "@tentacle-tv/core/generated/PlayerOrder";
import type { SurfaceHandle } from "../engine/surface";

type Ask = <I extends Intent>(door: CoreDoor, intent: I) => Promise<{ ok: boolean; data?: unknown; code?: string }>;

/** Ce que l'app prête à la séance. */
export interface SessionPorts {
  /** La porte du moteur, une fois son démarrage tranché ; `null` : il n'y en a pas. */
  door: () => Promise<CoreDoor | null>;
  ask: Ask;
  /** Où l'app doit aller. */
  leave: (to: PlayerExit) => void;
}

/** Remet un ordre au lecteur que l'app mène ; ce qu'il ne sait pas faire, il l'ignore. */
export function relayTo(surface: SurfaceHandle | null, order: PlayerOrder): void {
  if (order.kind === "seek") surface?.seek?.(order.seconds);
  else if (order.kind === "audio") surface?.audio?.(order.pick);
  else if (order.kind === "subtitle") surface?.subtitle?.(order.subtitle);
  else if (order.kind === "checkStream") surface?.checkStream?.();
}
