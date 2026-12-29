/**
 * CE QUE LA SOIRÉE FAIT À L'APP : le moteur dit la salle, les messages à montrer, le titre à suivre, une invitation ; ici, on
 * montre, on dit, on y va. Ce que fait le groupe : dans le lecteur, au-dessus de la barre (`around.notices`) ; ailleurs, l'avis de l'app.
 */
import { whenCoreDoorSettled } from "@tentacle-tv/api-client";
import { i18n } from "@tentacle-tv/shared";
import type { CoreEvent } from "@tentacle-tv/core";
import type { Said } from "@tentacle-tv/core/generated/Said";
import type { WtFollow } from "@tentacle-tv/core/generated/WtFollow";
import type { WtNoticeTone } from "@tentacle-tv/core/generated/WtNoticeTone";
import { toast } from "@/kit/shell";
import type { IconName } from "@/kit";
import { say } from "@/utils/said";
import { AFFINITY, HALL, isWatching, openAffinityPage, pathNow, watchTogether } from "./roomPaths";
import { showRoom } from "./roomStore";

const ICON: Readonly<Record<WtNoticeTone, IconName>> = { success: "check-bold", error: "warning_circle-regular", info: "users_three-regular" };

const words = (said: Said) => say(said, i18n.t.bind(i18n) as unknown as Parameters<typeof say>[1]);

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
      if (event.follow) follow(event.follow);
      return;
    case "chat": return showRoom({ chat: event.view });
    case "affinity": return showRoom({ affinity: event.view });
    case "around":
      showRoom({ around: event.view });
      for (const { tone, text, staysMs } of event.toasts) toast({ text: words(text), icon: ICON[tone], duration: staysMs });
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
