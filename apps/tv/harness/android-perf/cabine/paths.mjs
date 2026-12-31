// Où vit la cabine Android : hors du dépôt, partagée par toutes les sessions.
import os from "node:os";
import path from "node:path";

export const ROOT = process.env.ANDROID_CABINE_DIR ?? path.join(os.homedir(), ".cache/tentacle-test/tv-vagues/android");
export const PHOTOS = path.join(ROOT, "../photos-android");
export const SDK = process.env.ANDROID_HOME ?? path.join(os.homedir(), "Library/Android/sdk");
export const AVD = process.env.ANDROID_CABINE_AVD ?? "Lite_API31_2G";
/** Le relais d'images et le faux serveur (gardés d'un passage à l'autre). */
export const PORT = Number(process.env.PERF_PORT ?? 3111);
export const BACKEND_PORT = PORT + 10;
/** Le relais du banc UI : une build Release cherche son serveur de développement sur 8081 (`getDevServer`). */
export const UI_BENCH_PORT = PORT + 20;
export const DEVICE_DEV_PORT = 8081;
