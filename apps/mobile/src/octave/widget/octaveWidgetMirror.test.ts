/** Les widgets d'Octave : l'app écrit ce qu'ils lisent, avec la même forme, dans le même groupe, et par les mêmes adresses. */
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { widgetAskOf } from "./widgetLink";

const mobile = join(dirname(fileURLToPath(import.meta.url)), "../../..");
const read = (path: string) => readFileSync(join(mobile, path), "utf8");
const GROUP = "group.com.tentacle.mobile";
const target = "targets/TransferLiveActivity";

describe("les widgets d'Octave", () => {
  it("la forme des données est la MÊME dans l'app et dans l'extension", () => {
    expect(read("modules/octave-audio/ios/OctaveWidgetData.swift")).toBe(read(`${target}/OctaveWidgetData.swift`));
  });

  it("l'app et l'extension ont droit au même groupe, celui que le code nomme", () => {
    for (const file of ["ios/TentacleTV/TentacleTV.entitlements", `${target}/TransferLiveActivity.entitlements`]) expect(read(file), file).toContain(`<string>${GROUP}</string>`);
    expect(JSON.parse(read("app.json")).expo.ios.entitlements["com.apple.security.application-groups"]).toEqual([GROUP]);
    expect(read(`${target}/OctaveWidgetData.swift`)).toContain(`static let group = "${GROUP}"`);
    expect(read("ios/TentacleTV.xcodeproj/project.pbxproj").match(/CODE_SIGN_ENTITLEMENTS = TransferLiveActivity\/TransferLiveActivity\.entitlements;/g)).toHaveLength(2);
  });

  it("chaque adresse posée par un widget est comprise par l'app", () => {
    const links = read(`${target}/OctaveWidgetParts.swift`);
    expect(links).toContain('"tentacle://octave-resume"');
    expect(widgetAskOf("tentacle://octave-resume")).toEqual({ kind: "resume" });
    expect(links).toContain('"tentacle://octave-play"');
    expect(widgetAskOf("tentacle://octave-play?playlist=ab%20c")).toEqual({ kind: "playlist", id: "ab c" });
  });

  it("rien de secret ne s'écrit : ni adresse, ni jeton dans la forme des données", () => {
    expect(read(`${target}/OctaveWidgetData.swift`)).not.toMatch(/var \w*(url|token|server|address)\w*:/i);
  });
});
