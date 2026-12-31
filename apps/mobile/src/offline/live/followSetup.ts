/**
 * Ce que l'app donne une fois au moteur pour suivre un lot hors de l'app (écran verrouillé, notification, annonce
 * « Prêt à regarder hors ligne ») : ses mots, dans sa langue, et les deux réglages. Redonné quand l'un d'eux change ; le
 * reste se passe sans JavaScript.
 *
 * Les phrases partent avec leurs places (`{{count}}`, `{{time}}`…) : c'est le moteur qui compte et qui remplit.
 */
import { i18n } from "@tentacle-tv/shared";
import type { OfflineCountWords } from "@tentacle-tv/core/generated/OfflineCountWords";
import type { OfflineFollowSetup } from "@tentacle-tv/core/generated/OfflineFollowSetup";
import { isLiveTransfers, isNotifyReady, subscribeDeviceSettings } from "../deviceSettings";
import { askOfflineNow } from "../engine/askOffline";

/** La phrase telle que la traduction l'écrit ; le singulier et le pluriel sont deux clés. */
function say(key: string): string {
  const from = (language: string): string | undefined => i18n.getResource(language, "offline", key) as string | undefined;
  return from(i18n.resolvedLanguage ?? i18n.language) ?? from("en") ?? "";
}
const counted = (key: string): OfflineCountWords => ({ one: say(`${key}_one`), other: say(`${key}_other`) });

export function followSetup(): OfflineFollowSetup {
  return {
    lang: i18n.language,
    live: isLiveTransfers(),
    notifyReady: isNotifyReady(),
    words: {
      channel: say("transferNotifChannel"), pauseAll: say("pauseAll"),
      titles: counted("liveCount"), series: counted("liveSeries"),
      readyIn: say("liveReadyIn"), readyInTime: say("liveReadyInText"),
      estimating: say("liveEstimating"), finalizing: say("liveFinalizing"),
      waitingWifi: say("liveWaitingWifi"), waitingNetwork: say("liveWaitingNetwork"), paused: say("livePaused"), retrying: say("liveRetrying"),
      transfers: say("transferNotifTitle"), preparing: counted("transferNotifBody"),
      readyTitle: say("readyNotifTitle"), ready: counted("readyNotifBody"), readySeries: say("readyNotifBodySeries"),
      diskFullTitle: say("diskFullNotifTitle"), diskFull: say("diskFullNotifBody"),
    },
  };
}

const tell = (): void => void askOfflineNow({ domain: "offline", type: "followTransfers", setup: followSetup() }).catch(() => undefined);

/** AVANT l'ouverture de la base : la notification d'Android a son texte dès le premier transfert. Une fois par lancement. */
export function followTransfers(): void {
  tell();
  i18n.on("languageChanged", tell);
  subscribeDeviceSettings(tell);
}
