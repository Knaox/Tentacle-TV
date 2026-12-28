/**
 * L'économie de données, telle que le MOTEUR la tranche (`core/…/connectivity/data_saver.rs`) : le réglage de cet
 * appareil, et ce qu'il vaut maintenant. Ici, son reflet ; la décision est rendue aux couches réseau d'`api-client`
 * (hubs de l'accueil, adresses d'images, rapports de lecture), qui la lisent à l'exécution.
 */
import { askCore, onCoreDoorReady, setDataSaverActive, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { DataSaverSetting } from "@tentacle-tv/core/generated/DataSaverSetting";
import type { DataSaverNow } from "@tentacle-tv/core/generated/DataSaverNow";

export type { DataSaverSetting };

let view: DataSaverNow = { setting: "auto", active: false };
const listeners = new Set<() => void>();

function hear(next: DataSaverNow): void {
  view = next;
  setDataSaverActive(next.active);
  for (const listener of [...listeners]) listener();
}

/** Suit le moteur, dès que sa porte est là. Une fois par lancement (`core/coreBoot.ts`). */
export function followEngineDataSaver(): void {
  onCoreDoorReady((door) => {
    door.subscribe((event) => {
      if (event.domain === "connectivity" && event.type === "dataSaver") hear(event.view);
    });
    void askCore(door, { domain: "connectivity", type: "dataSaver" }).then((answer) => {
      if (answer.ok) hear(answer.data);
    });
  });
}

export const getDataSaverSetting = (): DataSaverSetting => view.setting;

/** Ce que le réglage vaut maintenant, sur ce réseau. */
export const isDataSaverActive = (): boolean => view.active;

/** Montré aussitôt ; le moteur l'écrit, et dit ce qu'il vaut. */
export function setDataSaverSetting(setting: DataSaverSetting): void {
  if (view.setting === setting) return;
  hear({ ...view, setting });
  void whenCoreDoorSettled().then(async (door) => {
    const answer = door && (await askCore(door, { domain: "connectivity", type: "setDataSaver", setting }));
    if (answer?.ok) hear(answer.data);
  });
}

export function subscribeDataSaver(listener: () => void): () => void {
  listeners.add(listener);
  return () => void listeners.delete(listener);
}
