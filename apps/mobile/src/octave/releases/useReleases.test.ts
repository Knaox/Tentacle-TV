import { beforeEach, describe, expect, it, vi } from "vitest";
import type { OctaveReleasesView } from "@tentacle-tv/core/generated/octave/OctaveReleasesView";

const engine = vi.hoisted(() => ({ now: null as unknown, tell: (_event: unknown): void => undefined, asked: [] as object[], refuses: false }));
vi.mock("react", () => ({ useSyncExternalStore: (subscribe: (tell: () => void) => unknown, read: () => unknown) => { subscribe(() => undefined); return read(); } }));
vi.mock("@tentacle-tv/api-client", () => ({
  onCoreDoorReady: (attach: (door: object) => void) => attach({ subscribe: (tell: (event: unknown) => void) => { engine.tell = tell; } }),
  askCore: () => Promise.resolve({ ok: true, data: { now: engine.now } }),
  askOrRefuse: (intent: object) => { engine.asked.push(intent); return engine.refuses ? Promise.reject(new Error("no")) : Promise.resolve(true); },
  useCoreQuery: () => ({ data: undefined }),
}));

const at = (phase: string) => ({ release: { phase }, into: null }) as unknown as OctaveReleasesView;
const say = (view: OctaveReleasesView) => engine.tell({ domain: "octave", type: "releasesChanged", view });
const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

describe("l'import d'une sortie, suivi du moteur", () => {
  beforeEach(() => {
    vi.resetModules();
    engine.now = { release: null, into: null };
    engine.asked = [];
    engine.refuses = false;
  });

  it("retrouve l'import en cours quand le JavaScript repart", async () => {
    engine.now = at("sending");
    const { useReleasesNow } = await import("./useReleases");
    useReleasesNow();
    await settle();
    expect(useReleasesNow().release?.phase).toBe("sending");
  });

  it("chaque pas dit l'état d'avant : la fin ne s'annonce qu'une fois", async () => {
    const { followReleases } = await import("./useReleases");
    const steps: string[] = [];
    const stop = followReleases((before, after) => void steps.push(`${before.release?.phase ?? "-"}>${after.release?.phase ?? "-"}`));
    say(at("sending"));
    say(at("done"));
    stop();
    say(at("failed"));
    expect(steps).toEqual(["->sending", "sending>done"]);
  });

  it("un geste refusé ne lève rien", async () => {
    const { actOnReleases } = await import("./useReleases");
    expect(await actOnReleases({ op: "link", url: "https://a.bandcamp.com/album/b" })).toBe(true);
    expect(engine.asked).toEqual([{ domain: "octave", type: "releaseAct", op: "link", url: "https://a.bandcamp.com/album/b" }]);
    engine.refuses = true;
    expect(await actOnReleases({ op: "resume" })).toBe(false);
  });
});
