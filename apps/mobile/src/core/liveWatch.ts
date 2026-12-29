/**
 * LES AJOUTS EN DIRECT : le moteur veille (le canal du serveur Tentacle, ou la socket du compte chez Jellyfin) et dit ce
 * qui est périmé ; les écrans montrés se relisent. Au premier plan seulement : en arrière-plan, une connexion tenue
 * réveillerait la radio pour des écrans que personne ne regarde. Au retour, `liveStart` rattrape ce qui a bougé.
 */
import { AppState } from "react-native";
import { askCore, getCoreSession, onCoreDoorReady, subscribeCoreSession, whenCoreDoorSettled } from "@tentacle-tv/api-client";

async function watch(on: boolean): Promise<void> {
  const door = await whenCoreDoorSettled();
  // Sans séance, il n'y a rien à veiller : la connexion rappellera (`subscribeCoreSession`).
  if (door && (!on || getCoreSession() !== null)) await askCore(door, { domain: "library", type: on ? "liveStart" : "liveStop" });
}

let started = false;

/** Une fois, au démarrage du moteur. */
export function followLiveLibrary(): void {
  if (started) return;
  started = true;
  let on = AppState.currentState !== "background";
  onCoreDoorReady(() => { if (on) void watch(true); });
  // Changer de compte en cours de route, le moteur s'en charge ; se connecter la première fois, c'est ici.
  subscribeCoreSession(() => { if (on) void watch(true); });
  AppState.addEventListener("change", (state) => {
    // `inactive` (centre de notifications, appel) ne coupe rien : on revient dans la seconde.
    const next = state === "active" ? true : state === "background" ? false : on;
    if (next !== on) void watch((on = next));
  });
}
