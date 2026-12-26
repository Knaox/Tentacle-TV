import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const mobile = join(__dirname, "../..");
const read = (path: string) => readFileSync(join(mobile, path), "utf8");
const files = readdirSync(join(mobile, "assets/fonts")).filter((name) => name.endsWith(".ttf")).sort();

describe("les polices du kit, embarquées dans l'app", () => {
  it("iOS : chaque fichier est déclaré et copié dans l'app", () => {
    const declared = read("ios/TentacleTV/Info.plist").match(/<key>UIAppFonts<\/key>\s*<array>([\s\S]*?)<\/array>/)?.[1] ?? "";
    expect([...declared.matchAll(/<string>(.+?)<\/string>/g)].map((found) => found[1]).sort()).toEqual(files);
    const project = read("ios/TentacleTV.xcodeproj/project.pbxproj");
    for (const file of files) expect(project, file).toContain(`/* ${file} in Resources */,`);
  });

  it("Android : le dossier entier part dans l'APK", () => {
    expect(read("android/app/build.gradle")).toContain('from("$projectDir/../../assets/fonts")');
  });

  it("chaque famille employée par le kit a son fichier", () => {
    const used = [...read("src/kit/text/type.ts").matchAll(/"((?:Figtree|Bricolage\w*)-W\d+)"/g)].map((found) => `${found[1]}.ttf`);
    expect(used.length).toBeGreaterThan(0);
    for (const file of [...used, "TentacleIcons.ttf"]) expect(files).toContain(file);
  });
});
