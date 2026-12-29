/**
 * Ce que CET appareil sait jouer, dit au moteur en ouvrant une lecture (`PlayerSetup`) : ses deux lecteurs, sa langue,
 * son nom. Aucun choix ici : quel lecteur lit, dans quelle qualité, avec quelles pistes, le moteur en décide.
 */
import { Platform } from "react-native";
import { i18n } from "@tentacle-tv/shared";
import type { PlayerSetup } from "@tentacle-tv/core/generated/PlayerSetup";
import { MOBILE_VERSION } from "@/core/deviceIdentity";
import { isAirPlayRouteActive, isMpvAvailable, supportsAv1HardwareDecode } from "../../../modules/mpv-player";

const IOS = Platform.OS === "ios";

/** « Tentacle 1.41.0, iOS 26.3 » : l'app et son système, pour les détails d'un échec transmis à l'administrateur. */
function appLabel(): string {
  const system = Platform.OS === "ios" ? (Platform.isPad ? "iPadOS" : "iOS") : "Android";
  return `Tentacle ${MOBILE_VERSION}, ${system} ${String(Platform.Version)}`;
}

/** Relu à chaque lecture : la langue et la sortie du son changent. */
export function playerSetup(): PlayerSetup {
  const t = i18n.getFixedT(i18n.language, "player");
  return {
    device: {
      kind: "mobile",
      system: IOS ? "ios" : "android",
      mpv: isMpvAvailable(),
      av1Hardware: IOS && supportsAv1HardwareDecode(),
      airPlay: IOS && isAirPlayRouteActive(),
    },
    app: appLabel(),
    locale: i18n.language,
    words: {
      default: t("panels.trackDefault"),
      forced: t("panels.trackForced"),
      external: t("panels.trackExternal"),
      fallback: t("trackFallback", { index: "{{index}}" }),
    },
    checksStream: true,
    accountPassages: true,
    // mpv et une télé se mènent sans JavaScript, qu'un téléphone endort ; le lecteur du système (`react-native-video`) reste à l'app.
    native: ["mpv", "cast"],
    holdReports: false,
  };
}
