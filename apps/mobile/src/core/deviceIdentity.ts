/**
 * Qui est cet appareil pour Jellyfin — UNE source, lue par le client Jellyfin de l'app
 * (`providers/AppProviders.tsx`) et par le moteur (`coreBoot.ts`) : les deux s'annoncent sous la
 * même identité, sinon Jellyfin verrait deux appareils.
 */
import { Platform } from "react-native";

export const MOBILE_DEVICE_NAME = Platform.OS === "android" ? "Tentacle-Android" : "Tentacle-iOS";
export const MOBILE_CLIENT_NAME = "Tentacle TV - Mobile";
export const MOBILE_VERSION: string = require("../../package.json").version ?? "1.0.0";
