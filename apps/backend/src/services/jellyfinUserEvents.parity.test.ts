/**
 * Parité du relais des évènements de Jellyfin avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/live/relay.rs`) : intention
 * `library.liveJellyfinEvents` — des évènements dans l'ordre, et ce que
 * chacun fait rafraîchir (les rangées diffusées), anti-doublon compris.
 */
import { beforeEach, describe, vi } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";

const broadcasts: Array<{ userId: string | null; carousel: string }> = [];
vi.mock("./wsManager", () => ({
  broadcastAll: (carousel: string) => broadcasts.push({ userId: null, carousel }),
  broadcastToUser: (userId: string, carousel: string) => broadcasts.push({ userId, carousel }),
}));
vi.mock("./jellyfinLibraryListeners", () => ({ notifyLibraryListeners: () => undefined }));
vi.mock("./libraryAddedNotifier", () => ({ poke: () => undefined }));
vi.mock("./reco/jobs", () => ({ pokeProfile: () => undefined }));
vi.mock("./reco/candidates/libraryMemo", () => ({ refreshLibraryMemo: () => undefined }));
vi.mock("./search/catalog", () => ({ markCatalogChanged: () => undefined }));
vi.mock("./search/userAccess", () => ({ markAllUserAccessStale: () => undefined, refreshUserAccess: () => undefined }));
vi.mock("../music/events/musicLiveEvents", () => ({ onJellyfinUserDataChanged: () => Promise.resolve() }));

import { relayLibraryChanged, relayUserDataChanged, resetJellyfinUserEventsForTests } from "./jellyfinUserEvents";


interface LiveEvent {
  messageType: string;
  data: unknown;
  now: number;
}
const T0 = 1_794_000_000_000;
const lib = (now: number, added = 1): LiveEvent => ({ messageType: "LibraryChanged", data: { ItemsAdded: Array.from({ length: added }, (_, i) => `i${i}`) }, now });
const user = (now: number, UserId: unknown): LiveEvent => ({ messageType: "UserDataChanged", data: { UserId, UserDataList: [] }, now });

const CASES: ParityInput<{ events: LiveEvent[] }>[] = [
  { name: "aucun évènement", input: { events: [] } },
  { name: "une bibliothèque changée", input: { events: [lib(T0)] } },
  { name: "bibliothèque : deux évènements à moins de deux secondes n'en font qu'un", input: { events: [lib(T0), lib(T0 + 1_999), lib(T0 + 2_000), lib(T0 + 3_000), lib(T0 + 4_000)] } },
  { name: "données d'un compte", input: { events: [user(T0, "u1")] } },
  { name: "comptes : l'anti-doublon est par compte", input: { events: [user(T0, "u1"), user(T0 + 500, "u2"), user(T0 + 900, "u1"), user(T0 + 2_100, "u1"), user(T0 + 2_400, "u2"), user(T0 + 2_500, "u2")] } },
  { name: "compte illisible : rien", input: { events: [user(T0, ""), user(T0, 42), user(T0, null), { messageType: "UserDataChanged", data: null, now: T0 }, { messageType: "UserDataChanged", data: "u1", now: T0 }] } },
  { name: "bibliothèque et comptes mêlés, et un message d'un autre genre", input: { events: [lib(T0), user(T0 + 10, "u1"), { messageType: "Sessions", data: [], now: T0 + 20 }, lib(T0 + 30), user(T0 + 2_500, "u1"), lib(T0 + 2_600)] } },
  { name: "tout premier évènement très tôt (heure proche de zéro)", input: { events: [lib(1_500), lib(2_100), user(1_000, "u1"), user(2_000, "u1")] } },
];

describe("relais des évènements de Jellyfin — parité", () => {
  beforeEach(() => vi.spyOn(console, "log").mockImplementation(() => undefined));
  parityCases("library/live-jellyfin-events.cases.json", CASES, ({ events }) => {
    resetJellyfinUserEventsForTests();
    // L'état du relais n'est pas lisible : on le déduit de ce qu'il a diffusé.
    const state = { lastLibraryAt: 0, lastUserDataAt: {} as Record<string, number> };
    const refreshed = events.map((event) => {
      broadcasts.length = 0;
      if (event.messageType === "LibraryChanged") relayLibraryChanged(event.data, event.now);
      if (event.messageType === "UserDataChanged") relayUserDataChanged(event.data, event.now);
      const userId = broadcasts[0]?.userId ?? null;
      if (broadcasts.length > 0) {
        if (userId === null) state.lastLibraryAt = event.now;
        else state.lastUserDataAt[userId] = event.now;
      }
      return { userId, carousels: broadcasts.map((sent) => sent.carousel) };
    });
    return { state, refreshed };
  });
});
