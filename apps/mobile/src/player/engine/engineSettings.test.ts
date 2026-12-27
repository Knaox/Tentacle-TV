import { beforeEach, describe, expect, it, vi } from "vitest";
import type { StorageAdapter } from "@tentacle-tv/api-client";
import { configureEngineSettings, getEngineSettings, setEngineSetting } from "./engineSettings";

const sent = vi.hoisted(() => [] as unknown[]);
vi.mock("@/core/deviceSettings", () => ({ sendDeviceSetting: (change: unknown) => { sent.push(change); } }));
beforeEach(() => { sent.length = 0; });

function memoryStorage(seed: Record<string, string> = {}): StorageAdapter & { data: Map<string, string> } {
  const data = new Map(Object.entries(seed));
  return {
    data,
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => { data.set(key, value); },
    removeItem: (key) => { data.delete(key); },
  } as StorageAdapter & { data: Map<string, string> };
}

describe("réglage « Adapter la fréquence de l'écran »", () => {
  it("est allumé par défaut", () => {
    configureEngineSettings(memoryStorage());
    expect(getEngineSettings().matchFrameRate).toBe(true);
  });

  it("se coupe tout de suite, et c'est le moteur qui l'écrit", () => {
    const storage = memoryStorage();
    configureEngineSettings(storage);
    setEngineSetting("matchFrameRate", false);
    expect(getEngineSettings().matchFrameRate).toBe(false);
    setEngineSetting("matchFrameRate", false);
    expect(sent).toEqual([{ setting: "matchFrameRate", value: false }]);
    expect(storage.data.size).toBe(0);
  });

  it("se relit sous la clé de toujours", () => {
    configureEngineSettings(memoryStorage({ tentacle_match_frame_rate: "0", tentacle_video_engine: "native" }));
    expect(getEngineSettings()).toMatchObject({ matchFrameRate: false, engine: "native" });
  });
});

describe("sous-titres : défauts du téléphone", () => {
  it("160 % et en bas pour qui n'a jamais réglé", () => {
    configureEngineSettings(memoryStorage());
    expect(getEngineSettings().subtitleScale).toBe(1.6);
    expect(getEngineSettings().subtitlePosition).toBe(100);
  });

  it("garde la valeur de qui a déjà réglé, même 100 %", () => {
    configureEngineSettings(memoryStorage({ tentacle_sub_scale: "1", tentacle_sub_pos: "80" }));
    expect(getEngineSettings().subtitleScale).toBe(1);
    expect(getEngineSettings().subtitlePosition).toBe(80);
  });
});
