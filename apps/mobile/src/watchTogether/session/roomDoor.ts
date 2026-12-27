/**
 * Parler de la soirée au moteur. Un geste refusé se dit ici, une fois, sauf quand le moteur l'a déjà dit lui-même (le canal
 * de Jellyfin qui ne passe pas).
 */
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import { i18n } from "@tentacle-tv/shared";
import type { WatchTogetherIntent } from "@tentacle-tv/core/generated/WatchTogetherIntent";
import type { WatchTogetherAnswer } from "@tentacle-tv/core/generated/WatchTogetherAnswer";
import type { WtAffinityIntent } from "@tentacle-tv/core/generated/WtAffinityIntent";
import type { WtAffinityLaunchTarget } from "@tentacle-tv/core/generated/WtAffinityLaunchTarget";
import { toast } from "@/kit/shell";
import { showRoom } from "./roomStore";

type Data<K extends WatchTogetherIntent["type"]> = Extract<WatchTogetherAnswer, { type: K }> extends { data: infer D } ? D : undefined;
export type RoomReply<K extends WatchTogetherIntent["type"]> = { ok: true; data: Data<K> } | { ok: false; code: string };

export async function askRoom<I extends WatchTogetherIntent>(intent: I): Promise<RoomReply<I["type"]>> {
  const door = await whenCoreDoorSettled();
  if (!door) return { ok: false, code: "no_engine" };
  const reply = await askCore(door, { domain: "watchTogether", ...intent });
  return (reply.ok ? { ok: true, data: reply.data } : { ok: false, code: reply.code ?? "refused" }) as RoomReply<I["type"]>;
}

/** Un geste : vrai s'il est passé ; refusé, il se dit. */
export async function doInRoom(intent: WatchTogetherIntent, refused = "errorGeneric"): Promise<boolean> {
  const reply = await askRoom(intent);
  if (reply.ok) return true;
  if (!reply.code.startsWith("wt_channel")) toast({ text: i18n.t(`watchTogether:${refused}`), icon: "warning_circle-regular" });
  return false;
}

/** Un geste de l'affinité ; sa vue revient aussitôt. */
export async function askAffinity(intent: WtAffinityIntent): Promise<void> {
  const reply = await askRoom({ type: "affinity", intent });
  if (reply.ok && reply.data.type === "view") showRoom({ affinity: reply.data.data });
}

/** « Regarder ensemble » d'un match : où aller, `null` si un autre a répondu avant. */
export async function launchMatch(): Promise<WtAffinityLaunchTarget | null> {
  const reply = await askRoom({ type: "affinity", intent: { type: "launch" } });
  return reply.ok && reply.data.type === "launch" ? reply.data.data : null;
}
