import { createElement } from "react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Intent } from "@tentacle-tv/core";
import { coreKey } from "./coreKey";
import { FakeCore, refuse } from "./testing";
import { useCoreGesture, type CoreGesture } from "./useCoreGesture";
import { useCoreQuery } from "./useCoreQuery";

let core: FakeCore;
let server = { favorite: false };
/** Les réponses du moteur aux gestes, tenues par l'essai. */
let settles: ((data: unknown) => void)[] = [];
let shown: unknown;
let gesture: CoreGesture<boolean, Intent>;
const refused = vi.fn();
const fiche = { domain: "library", type: "ficheView", itemId: "m" } as const;

beforeEach(async () => {
  server = { favorite: false };
  settles = [];
  refused.mockClear();
  core = await new FakeCore().start();
  core.on("library.ficheView", () => ({ ...server }));
  core.on("library.setUserData", () => new Promise((resolve) => settles.push(resolve)));
});
afterEach(() => core.stop());

function Rig() {
  shown = (useCoreQuery(fiche).data as { favorite: boolean } | undefined)?.favorite;
  gesture = useCoreGesture({
    ask: (on: boolean): Intent => ({ domain: "library", type: "setUserData", toggle: "favorite", itemId: "m", on }),
    show: (on, cache) => cache.patch(fiche as Intent, (view) => ({ ...(view as unknown as object), favorite: on }) as never),
    refused,
  });
  return null;
}

it("se voit tout de suite, et la relecture annoncée attend la fin du geste", async () => {
  await core.mount(createElement(Rig));
  await core.settle(() => void gesture.run(true));
  expect([shown, gesture.pending]).toEqual([true, true]);
  // Le moteur annonce pendant le geste : relire maintenant montrerait l'état d'avant.
  await core.emit({ domain: "freshness", type: "stale", about: [], titles: ["m"], names: null, here: true });
  expect([shown, core.count("library.ficheView")]).toEqual([true, 1]);
  server.favorite = true;
  await core.settle(() => settles[0]!({ userData: null }));
  expect([shown, gesture.pending, core.count("library.ficheView")]).toEqual([true, false, 2]);
});

it("refusé, il se défait et dit son code", async () => {
  await core.mount(createElement(Rig));
  await core.settle(() => void gesture.run(true));
  await core.settle(() => settles[0]!(refuse("jellyfin_forbidden")));
  expect([shown, gesture.code]).toEqual([false, "jellyfin_forbidden"]);
  expect(refused).toHaveBeenCalledWith("jellyfin_forbidden", true);
});

it("deux appuis partent l'un après l'autre, et le dernier reste à l'image", async () => {
  await core.mount(createElement(Rig));
  await core.settle(() => {
    void gesture.run(true);
    void gesture.run(false);
  });
  expect([shown, settles.length]).toEqual([false, 1]);
  // Le premier est refusé : l'image du second ne bouge pas.
  await core.settle(() => settles[0]!(refuse("timeout")));
  expect([shown, settles.length, gesture.pending]).toEqual([false, 2, true]);
  await core.settle(() => settles[1]!({ userData: null }));
  expect([shown, gesture.pending]).toEqual([false, false]);
});

it("un geste qui rend la vue relue la remplace, sans requête", async () => {
  core.on("library.navBar", () => ({ entries: ["accueil"] }));
  core.on("library.navBarPin", () => ({ entries: ["accueil", "ma liste"] }));
  const bar: Intent = { domain: "library", type: "navBar", core: [] } as unknown as Intent;
  let entries: unknown;
  let pin: CoreGesture<string, Intent>;
  function Bar() {
    entries = useCoreQuery(bar).data;
    pin = useCoreGesture({ ask: (key: string) => ({ domain: "library", type: "navBarPin", core: [], key, pin: true }) as unknown as Intent });
    return null;
  }
  await core.mount(createElement(Bar));
  await core.settle(() => void pin!.run("watchlist"));
  expect(entries).toEqual({ entries: ["accueil", "ma liste"] });
  expect(core.asked).toEqual(["library.navBar", "library.navBarPin"]);
  expect(core.client.getQueryState(coreKey(bar))?.isInvalidated).toBe(false);
});
