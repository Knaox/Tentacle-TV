/**
 * L'ÉCONOMIE D'ÉNERGIE du téléphone, lue une fois et suivie en direct. L'app s'y calme : ce qui bouge SANS FIN se pose (la vague
 * d'« À l'écoute », les barres du titre en cours, le point d'un transfert). Les gestes et les ouvertures, eux, ne changent pas.
 */
import { useSyncExternalStore } from "react";
import { isPowerSaving, onPowerSaver } from "../../modules/calm-loops";

let saving = isPowerSaving();
const watchers = new Set<() => void>();
onPowerSaver((on) => {
  if (on === saving) return;
  saving = on;
  watchers.forEach((tell) => tell());
});

const watch = (tell: () => void) => { watchers.add(tell); return () => { watchers.delete(tell); }; };
const read = () => saving;

export function usePowerSaver(): boolean {
  return useSyncExternalStore(watch, read, read);
}
