import { beforeEach, describe, expect, it, vi } from "vitest";
import type { WtSessionView } from "@tentacle-tv/core/generated/WtSessionView";

const asked: { type: string }[] = [];
const watchTogether = vi.fn();
const openHall = vi.fn();
let offline = false;
vi.mock("./roomDoor", () => ({ askRoom: async (intent: { type: string }) => { asked.push(intent); return { ok: true }; }, doInRoom: async (intent: { type: string }) => { asked.push(intent); return true; } }));
vi.mock("./roomPaths", () => ({ openHall, watchTogether }));
vi.mock("@/offline/connectivityStore", () => ({ isOfflineMode: () => offline }));
const { holdForTheRoom, launchForAll } = await import("./roomGate");
const { readRoom, showRoom } = await import("./roomStore");

const session = (change: Partial<WtSessionView>) => showRoom({ session: { choiceWaits: false, shownItemId: null, waitingItemId: null, live: false, room: { itemId: null }, ...change } as WtSessionView });

describe("un titre choisi, seul dans son groupe", () => {
  beforeEach(() => {
    asked.length = 0;
    offline = false;
    watchTogether.mockClear();
    openHall.mockClear();
  });

  it("attend dans la salle, avec la version et l'instant choisis, et part quand on le lance", async () => {
    session({ choiceWaits: true });
    const target = { itemId: "film", version: "4k", startSeconds: 0 };
    expect(holdForTheRoom(target)).toBe(true);
    expect(openHall).toHaveBeenCalled();
    expect(readRoom().session?.shownItemId).toBe("film");
    expect(asked).toEqual([{ type: "sessionProgram", itemId: "film" }]);
    await launchForAll();
    expect(watchTogether).toHaveBeenCalledWith(target);
  });

  it("part tout de suite à plusieurs, et hors ligne", () => {
    session({ choiceWaits: false });
    expect(holdForTheRoom({ itemId: "film" })).toBe(false);
    session({ choiceWaits: true });
    offline = true;
    expect(holdForTheRoom({ itemId: "film" })).toBe(false);
  });

  it("relancé quand plus personne ne le regarde : le moteur remet d'abord son heure en place", async () => {
    session({ shownItemId: "autre", room: { itemId: "autre" } as never });
    await launchForAll();
    expect(asked).toEqual([{ type: "sessionLaunch", itemId: "autre" }]);
    expect(watchTogether).toHaveBeenCalledWith({ itemId: "autre" });
  });
});
