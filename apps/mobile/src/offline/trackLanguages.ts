/**
 * Les langues choisies (par bibliothèque, par titre), DEMANDÉES au moteur : ce qui a été choisi hors ligne part au serveur, puis
 * l'appareil reprend sa copie, que la lecture d'un titre gardé emploie. La file, la copie et qui l'emporte sont à lui
 * (`accounts/library_prefs`) ; il reprend aussi ce que l'app d'avant avait laissé.
 */
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";

let lastAt = 0;

/** `minIntervalMs` : rien si la dernière est plus récente que cela. En direct, il n'y a rien à synchroniser. */
export async function syncTrackLanguages(minIntervalMs = 0): Promise<void> {
  if (Date.now() - lastAt < minIntervalMs) return;
  lastAt = Date.now();
  const door = await whenCoreDoorSettled();
  if (door) await askCore(door, { domain: "accounts", type: "libraryPrefsSync" });
}
