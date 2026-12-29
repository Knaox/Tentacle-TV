import { beforeEach, describe, expect, it, vi } from "vitest";
import type { OctaveDeviceSettingWrite } from "@tentacle-tv/core/generated/octave/OctaveDeviceSettingWrite";

const sent: OctaveDeviceSettingWrite[] = [];
vi.mock("./sendOctaveSetting", () => ({ sendOctaveSetting: (set: OctaveDeviceSettingWrite) => void sent.push(set) }));
vi.mock("../player/musicSettings", () => ({ setContinuous: () => undefined, useContinuous: () => true }));

const { configureOctaveSettings } = await import("./deviceSetting");
const { octaveAlbumSort, octaveAutoSync, octaveLiquidGlass, octaveSkipLaunchPin, octaveStartup, octaveTheme } = await import("./octaveSettings");
const { ENGINE_KEYS } = await import("../../core/engineKeys");

const kept = (values: Record<string, string> = {}) => ({ getItem: (key: string) => values[key] ?? null });

describe("Réglages d'Octave (mobile) : les défauts de Damien, jamais une réécriture", () => {
  beforeEach(() => {
    sent.length = 0;
    configureOctaveSettings(kept());
  });

  it("un appareil neuf : tenue à jour et code PIN au démarrage allumés", () => {
    expect(octaveAutoSync.get()).toBe(true);
    expect(octaveSkipLaunchPin.get()).toBe(true);
    expect(octaveStartup.get()).toBe("last");
    expect(octaveTheme.get()).toBe("same");
    expect(octaveLiquidGlass.get()).toBe(true);
    expect(octaveAlbumSort.get()).toBe("recent");
  });

  it("un choix déjà écrit (par une version d'avant, par le bureau) reste le sien", () => {
    configureOctaveSettings(kept({
      tentacle_octave_offline_autosync: "0", tentacle_octave_skip_launch_pin: "0", tentacle_octave_startup: "octave",
      tentacle_octave_theme: "light", tentacle_liquid_glass: "false", tentacle_octave_album_sort: "year",
    }));
    expect(octaveAutoSync.get()).toBe(false);
    expect(octaveSkipLaunchPin.get()).toBe(false);
    expect(octaveStartup.get()).toBe("octave");
    expect(octaveTheme.get()).toBe("light");
    // Liquid Glass d'Octave absent : la valeur de Tentacle.
    expect(octaveLiquidGlass.get()).toBe(false);
    expect(octaveAlbumSort.get()).toBe("year");
  });

  it("une valeur inconnue vaut le défaut", () => {
    configureOctaveSettings(kept({ tentacle_octave_startup: "ailleurs", tentacle_octave_theme: "rose", tentacle_octave_album_sort: "" }));
    expect([octaveStartup.get(), octaveTheme.get(), octaveAlbumSort.get()]).toEqual(["last", "same", "recent"]);
  });

  it("se montre tout de suite, part au moteur une fois par changement", () => {
    let calls = 0;
    const off = octaveSkipLaunchPin.subscribe(() => calls++);
    octaveSkipLaunchPin.set(false);
    octaveSkipLaunchPin.set(false);
    octaveTheme.set("dark");
    expect(octaveSkipLaunchPin.get()).toBe(false);
    expect(sent).toEqual([{ setting: "skipLaunchPin", value: false }, { setting: "theme", value: "dark" }]);
    expect(calls).toBe(1);
    off();
  });

  it("aucune de ses clés n'a deux maîtres", () => {
    for (const name of ["offline_autosync", "skip_launch_pin", "startup", "theme", "liquid_glass", "album_sort", "mode", "launch"]) {
      expect(ENGINE_KEYS.has(`tentacle_octave_${name}`), name).toBe(true);
    }
  });
});
