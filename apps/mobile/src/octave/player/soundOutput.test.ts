import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

/**
 * Le son sort VRAIMENT. Un banc sans carte son se sert d'une copie de l'app à la sortie muette, modifiée hors du dépôt : rien
 * ici ne sait se taire, ni par une option, ni par une variable d'environnement, ni « en développement seulement ».
 */
const MODULE = join(__dirname, "../../../modules/octave-audio");
const IOS = join(MODULE, "ios");
const ANDROID = join(MODULE, "android/src/main/java/expo/modules/octaveaudio");
const sources = (dir: string, ext: RegExp) => readdirSync(dir).filter((name) => ext.test(name)).map((name) => readFileSync(join(dir, name), "utf8"));

describe("la sortie du son", () => {
  it("iOS : mpv sort par l'appareil, et par lui seul", () => {
    const swift = sources(IOS, /\.swift$/).join("\n");
    expect(swift.match(/\("ao", "[^"]*"\)/g)).toEqual(['("ao", "audiounit")']);
    expect(swift).not.toMatch(/ProcessInfo|getenv/);
  });

  it("Android : aucune sortie de remplacement", () => {
    const kotlin = sources(ANDROID, /\.kt$/).join("\n");
    expect(kotlin).not.toMatch(/FakeAudio|NullAudio|SilentAudio|System\.getenv|getprop/);
  });
});
