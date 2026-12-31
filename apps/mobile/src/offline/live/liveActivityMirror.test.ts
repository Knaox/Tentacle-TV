/**
 * La Live Activity d'iOS tient à trois copies qui doivent rester d'accord :
 * l'état décrit dans l'extension de widget, celui du module natif, et ce que
 * le moteur envoie (`OfflineFollowCard`). Le projet iOS est COMMITÉ (la CI ne fait pas de
 * prebuild) : il doit porter l'extension telle que le plugin la pose.
 */

import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import type { OfflineFollowCard } from "@tentacle-tv/core/generated/OfflineFollowCard";

const mobile = join(dirname(fileURLToPath(import.meta.url)), "../../..");
const read = (path: string) => readFileSync(join(mobile, path), "utf8");
const { SOURCES, SHARED, ENTITLEMENTS, TARGET } = (await import(join(mobile, "plugins/withTransferLiveActivity.js"))) as {
  SOURCES: string[];
  SHARED: string[];
  ENTITLEMENTS: string;
  TARGET: string;
};

/** Ce que chaque plateforme lit de la carte du moteur. */
const IOS_KEYS = ["headline", "status", "readyInLabel", "phase", "percent", "deepLink", "endsAtMs", "barStartMs"] as const satisfies readonly (keyof OfflineFollowCard)[];
const ANDROID_KEYS = ["headline", "status", "percentText", "percent", "endsAtMs", "deepLink", "channel", "pauseLabel"] as const satisfies readonly (keyof OfflineFollowCard)[];

describe("Live Activity des transferts", () => {
  it("l'état est le MÊME dans le module natif et dans l'extension", () => {
    expect(read("modules/offline-storage/ios/TransferActivityAttributes.swift")).toBe(
      read(`targets/${TARGET}/TransferActivityAttributes.swift`),
    );
  });

  it("chaque plateforme lit la carte du moteur par ses vrais champs", () => {
    const bridge = read("modules/offline-storage/ios/LiveActivityBridge.swift");
    for (const key of IOS_KEYS) expect(bridge).toMatch(new RegExp(`(card\\[|date\\()"${key}"`));
    const notice = read("modules/offline-storage/android/src/main/java/expo/modules/offlinestorage/TransferNotice.kt");
    for (const key of ANDROID_KEYS) expect(notice).toContain(`("${key}"`);
  });

  it("le projet iOS commité porte les sources à jour de l'extension", () => {
    for (const file of [...SOURCES, "Info.plist", ENTITLEMENTS]) {
      expect(read(`ios/${TARGET}/${file}`), file).toBe(read(`targets/${TARGET}/${file}`));
    }
    const project = read("ios/TentacleTV.xcodeproj/project.pbxproj");
    expect(project).toContain(`PRODUCT_BUNDLE_IDENTIFIER = com.tentacle.mobile.${TARGET};`);
    expect(project).toContain("Embed Foundation Extensions");
    expect(read("ios/TentacleTV/Info.plist")).toMatch(/<key>NSSupportsLiveActivities<\/key>\s*<true\/>/);
  });

  it("chaque source est compilée dans l'extension, et celles des gestes d'Octave aussi dans l'application", () => {
    const project = read("ios/TentacleTV.xcodeproj/project.pbxproj");
    const built = (file: string) => project.split(`/* ${file} in Sources */ = {isa = PBXBuildFile`).length - 1;
    for (const file of SOURCES) expect(built(file), file).toBe(SHARED.includes(file) ? 2 : 1);
  });

  it("le plugin est déclaré dans app.json", () => {
    expect(JSON.parse(read("app.json")).expo.plugins).toContain(`./plugins/with${TARGET}`);
  });
});
