/**
 * LE COMPTE BLOQUÉ — désactivé, ou hors de ses heures —, tel que le moteur le tient (`core/…/accounts/access/held.rs`) : il lit la
 * route d'état, entend l'annonce du serveur et n'importe quel refus, relit quand il faut. Ici, la page à montrer, écrite par lui
 * dans la langue de l'app ; `null` : l'app se montre.
 */
import { useSyncExternalStore } from "react";
import { askCore, onCoreDoorReady } from "@tentacle-tv/api-client";
import type { CoreDoor } from "@tentacle-tv/core";
import type { AccountAccessPageView } from "@tentacle-tv/core/generated/AccountAccessPageView";
import { i18n } from "@tentacle-tv/shared";
import { deviceZone } from "./deviceZone";

let page: AccountAccessPageView | null = null;
const readers = new Set<() => void>();

/** Une lecture en retard ne remplace pas la suivante. */
let latest = 0;

async function read(door: CoreDoor): Promise<void> {
  const mine = ++latest;
  const answer = await askCore(door, { domain: "accounts", type: "accessPage", lang: i18n.language || "fr", zone: deviceZone(Date.now()) });
  if (mine !== latest || !answer.ok || (page === null && answer.data === null)) return;
  page = answer.data;
  for (const reader of [...readers]) reader();
}

/** Une fois, au démarrage du moteur. */
export function followAccountAccess(): void {
  onCoreDoorReady((door) => {
    door.subscribe((event) => { if (event.domain === "accounts" && event.type === "access") void read(door); });
    i18n.on("languageChanged", () => { if (page) void read(door); });
    void read(door);
  });
}

const subscribe = (reader: () => void) => {
  readers.add(reader);
  return () => void readers.delete(reader);
};
const current = () => page;

export const useAccountAccessPage = (): AccountAccessPageView | null => useSyncExternalStore(subscribe, current, current);
