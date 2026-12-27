import { Platform } from "react-native";
import type { LicensePlatform } from "@tentacle-tv/shared/licenses";

/** Ce qu'embarque l'app diffère d'un système à l'autre : la page « Licences » dit celui-ci. */
export const LICENSE_PLATFORM: LicensePlatform = Platform.OS === "ios" ? "ios" : "android";
