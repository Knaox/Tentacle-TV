import { beforeEach, describe, expect, it, vi } from "vitest";
import type { OctaveModeNow } from "@tentacle-tv/core/generated/octave/OctaveModeNow";

/** Le moteur d'essai : ce qu'il répond, et ce qu'il annonce. */
const engine = vi.hoisted(() => ({ here: null as unknown, tell: (_event: unknown): void => undefined, asked: [] as unknown[], started: true }));

vi.mock("@/core/coreLaunch", () => ({ whenCoreLaunched: () => Promise.resolve() }));
vi.mock("../settings/sendOctaveSetting", () => ({ sendOctaveSetting: () => undefined }));
vi.mock("../launch/octaveLaunch", () => ({ octaveLaunch: () => ({ inOctave: false }), markOctaveReached: () => undefined }));
vi.mock("@tentacle-tv/api-client", () => ({
  whenCoreDoorSettled: () => Promise.resolve(engine.started ? { subscribe: (tell: (event: unknown) => void) => { engine.tell = tell; } } : null),
  askCore: (_door: unknown, intent: unknown) => { engine.asked.push(intent); return Promise.resolve({ ok: true, data: engine.here }); },
}));
const hooks = vi.hoisted(() => ({ effects: [] as (() => void)[] }));
vi.mock("react", () => ({
  useSyncExternalStore: (subscribe: (tell: () => void) => unknown, read: () => unknown) => { subscribe(() => undefined); return read(); },
  useEffect: (effect: () => void) => void hooks.effects.push(effect),
}));

const OPEN: OctaveModeNow = { verdict: "open", switchShown: true, available: true };
const GONE: OctaveModeNow = { verdict: "leave", switchShown: false, available: false };
const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

async function load(kept: Record<string, string>) {
  vi.resetModules();
  const { configureOctaveMode } = await import("./octaveModeStore");
  configureOctaveMode({ getItem: (key: string) => kept[key] ?? null, setItem: () => undefined, removeItem: () => undefined });
  return import("./octaveHere");
}

const session = { tentacle_server_url: "https://srv", tentacle_user: JSON.stringify({ Id: "u1" }) };
const seen = (owner: string, available: boolean) => ({ ...session, tentacle_octave_launch: JSON.stringify({ owner, available }) });

describe("Octave est-il là, avant puis après le moteur", () => {
  beforeEach(() => {
    engine.asked = [];
    engine.started = true;
    engine.here = OPEN;
    hooks.effects = [];
  });

  it("à la première image : la photographie de CE compte, sinon on attend", async () => {
    expect((await load(seen("https://srv|u1", true))).useOctaveHere()).toEqual(OPEN);
    expect((await load(seen("https://srv|u2", true))).useOctaveHere().verdict).toBe("wait");
    expect((await load(seen("https://srv|u1", false))).useOctaveHere().verdict).toBe("wait");
    expect((await load(session)).useOctaveHere()).toEqual({ verdict: "wait", switchShown: false, available: false });
  });

  it("puis le moteur tranche, et dit chaque changement", async () => {
    const { useOctaveHere } = await load(session);
    useOctaveHere();
    await settle();
    expect(useOctaveHere()).toEqual(OPEN);
    engine.tell({ domain: "octave", type: "modeChanged", view: GONE });
    expect(useOctaveHere()).toEqual(GONE);
  });

  it("une page d'Octave ouverte le dit : la photographie se tient à jour", async () => {
    const { useOctaveEntered } = await load(session);
    useOctaveEntered();
    hooks.effects.forEach((effect) => effect());
    await settle();
    expect(engine.asked).toEqual([{ domain: "octave", type: "modeNow", entered: true }]);
  });

  it("sans moteur : les films, jamais une attente sans fin", async () => {
    engine.started = false;
    const { useOctaveHere } = await load(session);
    useOctaveHere();
    await settle();
    expect(useOctaveHere()).toEqual(GONE);
  });
});
