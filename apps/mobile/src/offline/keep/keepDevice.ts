/** Ce que le moteur doit savoir de ce téléphone pour dire ce qu'il lira seul : son système, et sa puce AV1. */
import { Platform } from "react-native";
import type { OfflineKeepDevice } from "@tentacle-tv/core/generated/OfflineKeepDevice";
import { supportsAv1HardwareDecode } from "../../../modules/mpv-player";

export const KEEP_DEVICE: OfflineKeepDevice = { system: Platform.OS === "ios" ? "ios" : "android", av1: supportsAv1HardwareDecode() };
