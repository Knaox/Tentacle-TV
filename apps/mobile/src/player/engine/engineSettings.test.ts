import { beforeEach, describe, expect, it, vi } from "vitest";
import type { DeviceSettings } from "@tentacle-tv/core/generated/DeviceSettings";

const core = vi.hoisted(() => ({ sent: [] as unknown[], kept: {} as Partial<DeviceSettings>, answer: Promise.resolve() }));
vi.mock("@/core/deviceSettings", () => ({ sendDeviceSetting: (change: unknown) => { core.sent.push(change); } }));
vi.mock("@/core/coreLaunch", () => ({ whenCoreLaunched: () => Promise.resolve() }));
vi.mock("@tentacle-tv/api-client", () => ({
  whenCoreDoorSettled: async () => ({}),
  askCore: async () => { await core.answer; return { ok: true, data: core.kept }; },
}));

/** Le module garde ce qu'il montre : chaque essai repart d'une app neuve. */
const fresh = async () => { vi.resetModules(); return import("./engineSettings"); };

beforeEach(() => {
  core.sent.length = 0;
  core.answer = Promise.resolve();
  core.kept = {
    player: "native", preferSystemAtmos: true, styledSubtitles: false, subtitleScale: 1, subtitlePosition: 80, matchFrameRate: false,
  };
});

describe("les réglages d'appareil du lecteur", () => {
  it("sont ceux que le moteur garde", async () => {
    const settings = await fresh();
    expect(settings.getEngineSettings()).toMatchObject({ engine: "auto", subtitleScale: 1.6, matchFrameRate: true });
    await settings.configureEngineSettings();
    expect(settings.getEngineSettings()).toEqual({
      engine: "native", preferSystemAtmos: true, styledSubtitlesViaMpv: false, subtitleScale: 1, subtitlePosition: 80, matchFrameRate: false,
    });
  });

  it("un choix se voit tout de suite, et c'est le moteur qui l'écrit, une fois", async () => {
    const settings = await fresh();
    settings.setEngineSetting("matchFrameRate", false);
    settings.setEngineSetting("matchFrameRate", false);
    expect(settings.getEngineSettings().matchFrameRate).toBe(false);
    expect(core.sent).toEqual([{ setting: "matchFrameRate", value: false }]);
  });

  it("un choix fait avant la réponse du moteur n'est pas défait par elle", async () => {
    const settings = await fresh();
    let answers: () => void = () => undefined;
    core.answer = new Promise((resolve) => { answers = resolve; });
    const reading = settings.configureEngineSettings();
    settings.setEngineSetting("engine", "mpv");
    answers();
    await reading;
    expect(settings.getEngineSettings().engine).toBe("mpv");
  });
});
