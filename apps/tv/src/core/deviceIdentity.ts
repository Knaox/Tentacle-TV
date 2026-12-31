import { Platform } from "react-native";

/**
 * Qui est cet appareil pour Jellyfin — UNE source, lue par le client Jellyfin de l'app (`appBackend.ts`) et par le moteur
 * (`coreBoot.ts`) : sous deux identités, Jellyfin verrait deux appareils.
 *
 * « Apple TV » sur tvOS (l'app s'identifiait à tort comme AndroidTV). Android conservé EXACTEMENT (pas d'espace) pour ne
 * pas changer l'identifiant des appareils déjà jumelés.
 */
export const TV_DEVICE_NAME = Platform.OS === "ios" ? "Apple TV" : "AndroidTV";
export const TV_CLIENT_NAME = "Tentacle TV - TV";
export const TV_VERSION: string = require("../../../../versions.json").tv ?? "0.9.2";
