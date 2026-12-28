/**
 * CE QUE LA SOIRÉE FAIT À L'APP : le moteur dit la salle, les messages à montrer, le titre à suivre, une invitation ; ici, on
 * montre, on dit, on y va. Les messages : dans le lecteur, au-dessus de la barre ; ailleurs, l'avis de l'app.
 */
import { whenCoreDoorSettled } from "@tentacle-tv/api-client";
import { i18n } from "@tentacle-tv/shared";
import type { CoreEvent } from "@tentacle-tv/core";
import type { WtAffinitySaid } from "@tentacle-tv/core/generated/WtAffinitySaid";
import type { WtFollow } from "@tentacle-tv/core/generated/WtFollow";
import { toast } from "@/kit/shell";
import type { IconName } from "@/kit";
import { WT_NOTICE_TTL_MS, pushWtNotice } from "../notices/wtNotices";
import { affinityWords } from "../affinity/affinityWords";
import { AFFINITY, HALL, isWatching, openAffinityPage, pathNow, watchTogether } from "./roomPaths";
import { showRoom } from "./roomStore";

const ICON: Record<string, IconName> = { success: "check-bold", error: "warning_circle-regular", info: "users_three-regular" };

export function sayInRoom(tone: string, text: string): void {
  if (isWatching()) pushWtNotice(tone === "success" || tone === "error" ? tone : "info", text);
  else toast({ text, icon: ICON[tone] ?? ICON.info, duration: WT_NOTICE_TTL_MS });
}

const say = (said: WtAffinitySaid) => affinityWords(said, i18n.t.bind(i18n));

/** Le dernier titre suivi : une entrée dans la salle dont le film part déjà n'ouvre pas la salle par-dessus. */
let followedAt = 0;
export const followedSince = (since: number): boolean => followedAt >= since;

/** La salle lance un titre : au lecteur, il prend la place du film ; assis dans la salle, on y va ; ailleurs, au premier du groupe. */
function follow({ itemId, firstLaunch }: WtFollow): void {
  const path = pathNow();
  if (path === `/watch/${itemId}`) return;
  if (!isWatching() && !firstLaunch && path !== HALL && path !== AFFINITY) return;
  followedAt = Date.now();
  watchTogether({ itemId });
}

function hear(event: CoreEvent): void {
  if (event.domain !== "watchTogether") return;
  switch (event.type) {
    case "session":
      showRoom({ session: event.view });
      for (const { kind, key, params } of event.toasts) sayInRoom(kind, i18n.t(`watchTogether:${key}`, params));
      if (event.follow) follow(event.follow);
      return;
    case "chat": return showRoom({ chat: event.view });
    case "affinity":
      showRoom({ affinity: event.view });
      for (const { tone, said } of event.toasts) sayInRoom(tone, say(said));
      return;
    // Un autre l'a lancée : elle s'ouvre chez tout le groupe.
    case "affinityDeckOpened": return openAffinityPage();
  }
}

let listening = false;

/** Une fois pour toutes ; le moteur ne dit rien tant qu'aucune soirée n'est ouverte. */
export async function listenToRoom(): Promise<void> {
  const door = await whenCoreDoorSettled();
  if (!door || listening) return;
  listening = true;
  door.subscribe(hear);
}
