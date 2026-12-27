/** Les mots de la notification des transferts d'Android, pour le natif qui la tient seul (`OfflineHost.kt`). */
import { i18n } from "@tentacle-tv/shared";
import type { OfflineHostWords } from "../../modules/offline-storage";

const MANY = 77;

export function hostWords(): OfflineHostWords {
  const say = (key: string, params?: Record<string, unknown>): string => String(i18n.t(`offline:${key}`, params));
  return {
    channel: say("transferNotifChannel"),
    title: say("transferNotifTitle"),
    one: say("transferNotifBody", { count: 1 }),
    // Le natif compte : la phrase au pluriel, son nombre remplacé par la place que le natif remplira.
    many: say("transferNotifBody", { count: MANY }).replace(String(MANY), "{count}"),
    progress: say("transferNotifProgress", { percent: "{percent}" }),
    pauseAll: say("pauseAll"),
  };
}
