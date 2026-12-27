import { createElement } from "react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { Intent } from "@tentacle-tv/core";
import { CoreScreenActive } from "./coreScreenActive";
import { attachCoreData } from "./coreData";
import { coreKey } from "./coreKey";
import { FakeCore, homeRow, refuse } from "./testing";
import { useCoreQuery, type CoreQuery } from "./useCoreQuery";

let core: FakeCore;
beforeEach(async () => {
  core = await new FakeCore().start();
});
afterEach(() => core.stop());

const seen: Record<string, CoreQuery<unknown>> = {};
function Rig({ name, intent }: { name: string; intent: Intent | null }) {
  seen[name] = useCoreQuery(intent);
  return null;
}
const rig = (name: string, intent: Intent | null) => createElement(Rig, { key: name, name, intent });
const fiche = (itemId: string): Intent => ({ domain: "library", type: "ficheView", itemId });

describe("demander", () => {
  it("rien à demander, puis la réponse, une seule demande pour deux écrans", async () => {
    core.on("library.ficheView", () => ({ title: "Alien" }));
    const show = await core.mount(rig("a", null));
    expect(seen.a!.status).toBe("loading");
    expect(core.asked).toEqual([]);
    await show([rig("a", fiche("1")), rig("b", { ...fiche("1"), imageSizes: undefined } as Intent)]);
    expect(seen.a).toMatchObject({ status: "ready", data: { title: "Alien" }, code: null });
    expect(seen.b!.data).toEqual({ title: "Alien" });
    expect(core.count("library.ficheView")).toBe(1);
  });

  it("un refus porte son code ; une relecture refusée garde ce qui est montré", async () => {
    let up = false;
    core.on("library.ficheView", () => (up ? { title: "Alien" } : refuse("jellyfin_unavailable")));
    await core.mount(rig("a", fiche("1")));
    expect(seen.a).toMatchObject({ status: "refused", code: "jellyfin_unavailable", data: undefined });
    up = true;
    await core.settle(() => seen.a!.reload());
    expect(seen.a).toMatchObject({ status: "ready", code: null });
    up = false;
    await core.settle(() => seen.a!.reload());
    expect(seen.a).toMatchObject({ status: "ready", data: { title: "Alien" }, code: "jellyfin_unavailable" });
  });

  it("une réponse fraîche ne repart pas quand l'écran se rouvre", async () => {
    core.on("library.ficheView", () => ({ title: "Alien" }));
    const show = await core.mount(rig("a", fiche("1")));
    await show(null);
    await show(rig("a", fiche("1")));
    expect(core.count("library.ficheView")).toBe(1);
  });
});

describe("ce que le moteur périme", () => {
  const cards = (id: string) => [{ item: { id } }];

  it("une lecture finie relit la reprise et la fiche, une fois, et pas les derniers ajouts", async () => {
    const asked: unknown[] = [];
    core.on("library.homeRowCards", (intent) => {
      asked.push(intent.row);
      return cards(String(intent.row));
    });
    core.on("library.ficheView", () => ({ played: false }));
    await core.mount([rig("resume", homeRow("resume")), rig("latest", homeRow("latest")), rig("fiche", fiche("m"))]);
    asked.length = 0;
    core.asked = [];
    // Un geste s'annonce en deux fois : le titre, puis ses rangées.
    await core.settle(() => {
      core.say({ domain: "freshness", type: "stale", about: [], titles: ["m"] });
      core.say({ domain: "freshness", type: "stale", about: ["resume", "nextUp", "watched"], titles: [] });
    });
    expect(asked).toEqual(["resume"]);
    expect(core.count("library.ficheView")).toBe(1);
  });

  it("une rangée se relit si elle montre le titre touché", async () => {
    core.on("library.homeRowCards", () => cards("m"));
    await core.mount(rig("latest", homeRow("latest")));
    await core.emit({ domain: "freshness", type: "stale", about: [], titles: ["ailleurs"] });
    expect(core.count("library.homeRowCards")).toBe(1);
    await core.emit({ domain: "freshness", type: "stale", about: [], titles: ["m"] });
    expect(core.count("library.homeRowCards")).toBe(2);
  });

  it("des nouvelles qui s'enchaînent se regroupent, et la dernière est toujours lue", async () => {
    let version = 0;
    core.on("library.homeRowCards", () => cards(`v${version}`));
    await core.mount(rig("resume", homeRow("resume")));
    core.asked = [];
    await core.settle(async () => {
      for (version = 1; version < 20; version += 1) {
        core.say({ domain: "freshness", type: "stale", about: ["resume"], titles: null });
        await new Promise((resolve) => setTimeout(resolve, 60));
      }
      core.say({ domain: "freshness", type: "stale", about: ["resume"], titles: null });
      await new Promise((resolve) => setTimeout(resolve, 700));
    });
    expect(core.count("library.homeRowCards")).toBeLessThan(10);
    expect(seen.resume!.data).toEqual(cards("v20"));
  });

  it("un écran recouvert ne se relit qu'en revenant devant, et seulement s'il a de quoi", async () => {
    core.on("library.ficheView", () => ({ played: false }));
    const screen = (active: boolean) => createElement(CoreScreenActive, { active, children: rig("fiche", fiche("m")) });
    const show = await core.mount(screen(true));
    await show(screen(false));
    await show(screen(true));
    expect(core.count("library.ficheView")).toBe(1);
    await show(screen(false));
    await core.emit({ domain: "freshness", type: "stale", about: [], titles: [] });
    expect(core.count("library.ficheView")).toBe(1);
    expect(seen.fiche!.status).toBe("ready");
    await show(screen(true));
    expect(core.count("library.ficheView")).toBe(2);
  });

  it("un autre compte : rien de l'ancien ne reste, tout se redemande", async () => {
    let user = "Knaoxtest";
    core.on("library.ficheView", () => ({ user }));
    await core.mount(rig("fiche", fiche("m")));
    user = "Knaoxtest2";
    let during: unknown = "?";
    await core.settle(() => {
      core.say({ domain: "freshness", type: "everything", forget: true });
      during = core.client.getQueryData(coreKey(fiche("m")));
    });
    expect(during).toBeUndefined();
    expect(seen.fiche!.data).toEqual({ user: "Knaoxtest2" });
  });
});

describe("à l'ouverture", () => {
  it("ce que le moteur a gardé se montre avant la réponse du serveur", async () => {
    core.kept = [{ intent: homeRow("resume"), data: ["gardé"], savedAtMs: 1 }];
    attachCoreData(core.client);
    await core.settle();
    let answer: (rows: string[]) => void = () => {};
    core.on("library.homeRowCards", () => new Promise((resolve) => (answer = resolve)));
    await core.mount(rig("resume", homeRow("resume")));
    expect(seen.resume).toMatchObject({ status: "ready", data: ["gardé"], refreshing: true });
    await core.settle(() => answer(["frais"]));
    expect(seen.resume).toMatchObject({ data: ["frais"], refreshing: false });
  });

  it("la séance reprise, puis le serveur connu : ce qui était gardé, et une seule lecture", async () => {
    attachCoreData(core.client);
    core.on("library.homeRowCards", () => ["avant"]);
    await core.mount(rig("resume", homeRow("resume")));
    core.asked = [];
    core.kept = [{ intent: homeRow("resume"), data: ["gardé"], savedAtMs: 1 }];
    let answer: (rows: string[]) => void = () => {};
    core.on("library.homeRowCards", () => new Promise((resolve) => (answer = resolve)));
    // Dans l'ordre où le moteur les dit : la séance, ce qui dépend du serveur, puis ce que le serveur sait faire.
    await core.settle(() => {
      core.say({ domain: "freshness", type: "everything", forget: true });
      core.say({ domain: "freshness", type: "stale", about: ["resume"], titles: null });
      core.say({ domain: "capabilities", type: "changed", settled: true, features: [] });
    });
    // Une nouvelle d'autre chose, dans la même poignée, n'y change rien.
    await core.emit({ domain: "freshness", type: "stale", about: ["kept"], titles: null });
    expect(seen.resume).toMatchObject({ status: "ready", data: ["gardé"], refreshing: true });
    await core.settle(() => answer(["frais"]));
    expect(seen.resume).toMatchObject({ data: ["frais"], refreshing: false });
    expect(core.count("library.homeRowCards")).toBe(1);
  });
});
