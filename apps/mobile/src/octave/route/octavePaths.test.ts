import { describe, expect, it } from "vitest";
import * as web from "@tentacle-tv/shared/octave/mode";
import { entityTarget, isOctaveTabRoot, octavePaths, octaveTabOf, OCTAVE_TAB_ROOTS } from "./octavePaths";

/** Les mêmes adresses partout : `core/parity/octave/mode.cases.json` tient celles du moteur sur celles du web. */
describe("les adresses d'Octave sont celles du moteur et du web", () => {
  it("chaque page, et l'identifiant encodé", () => {
    expect(Object.keys(octavePaths)).toEqual(Object.keys(web.octavePaths));
    for (const [name, path] of Object.entries(octavePaths)) {
      const same = web.octavePaths[name as keyof typeof web.octavePaths];
      if (typeof path === "string") expect(path).toBe(same);
      else expect(path("ext:a b:é/1")).toBe((same as (id: string) => string)("ext:a b:é/1"));
    }
  });

  it("l'onglet allumé, sa racine", () => {
    expect(OCTAVE_TAB_ROOTS).toEqual(web.OCTAVE_TAB_ROOTS);
    const paths = ["/octave", "/octave/", "/octave?x=1", "/octave/search?q=a", "/octave/device/", "/octave/liked", "/octave/playlist/a", "/octave/album/a", "/octave/mix/a", "/octaves", "/", "/(tabs)", "", "/octave/library/#x"];
    for (const path of paths) {
      expect([path, octaveTabOf(path, "search"), isOctaveTabRoot(path)]).toEqual([path, web.octaveTabOf(path, "search"), web.isOctaveTabRoot(path)]);
    }
  });

  it("un album, un artiste", () => {
    const external = { pluginId: "demo", id: "1" };
    expect(entityTarget({ jellyfinId: "jf", external })).toBe("jf");
    expect(entityTarget({ jellyfinId: null, external })).toBe("ext:demo:1");
    expect(entityTarget({ jellyfinId: null })).toBeNull();
  });
});
