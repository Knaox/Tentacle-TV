import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const mobile = join(__dirname, "../..");
const read = (path: string) => readFileSync(join(mobile, path), "utf8");
const files = readdirSync(join(mobile, "assets/fonts")).filter((name) => name.endsWith(".ttf")).sort();

/** Les noms que porte une police, par numéro (table `name`, les entrées Windows, en UTF-16). */
function windowsNames(file: Buffer): Map<number, string> {
  const names = new Map<number, string>();
  const tables = Array.from({ length: file.readUInt16BE(4) }, (_, rank) => 12 + rank * 16);
  const entry = tables.find((at) => file.toString("latin1", at, at + 4) === "name");
  if (entry === undefined) return names;
  const table = file.readUInt32BE(entry + 8);
  const texts = table + file.readUInt16BE(table + 4);
  for (let rank = 0; rank < file.readUInt16BE(table + 2); rank++) {
    const at = table + 6 + rank * 12;
    if (file.readUInt16BE(at) !== 3) continue;
    const start = texts + file.readUInt16BE(at + 10);
    names.set(file.readUInt16BE(at + 6), new TextDecoder("utf-16be").decode(file.subarray(start, start + file.readUInt16BE(at + 8))));
  }
  return names;
}

describe("les polices du kit, embarquées dans l'app", () => {
  it("iOS : chaque fichier est déclaré et copié dans l'app", () => {
    const declared = read("ios/TentacleTV/Info.plist").match(/<key>UIAppFonts<\/key>\s*<array>([\s\S]*?)<\/array>/)?.[1] ?? "";
    expect([...declared.matchAll(/<string>(.+?)<\/string>/g)].map((found) => found[1]).sort()).toEqual(files);
    const project = read("ios/TentacleTV.xcodeproj/project.pbxproj");
    for (const file of files) expect(project, file).toContain(`/* ${file} in Resources */,`);
  });

  // Sans eux, Apple rejette l'app ENTIÈRE à l'examen (ITMS-90853, « 'name' table usability »), alors que l'envoi passe : la
  // 1.50.0 y a perdu trois paquets. Le contrôle complet d'Apple, sur un Mac : `FontValidator -ios_only <police>` (note TN3214).
  it("iOS : chaque police dit sa famille, son style, son nom complet et son nom PostScript", () => {
    const shipped = [...files.map((name) => `assets/fonts/${name}`), "modules/mpv-player/ios/Fonts/NotoSans-Regular.ttf"];
    for (const path of shipped) {
      const names = windowsNames(readFileSync(join(mobile, path)));
      for (const id of [1, 2, 4, 6]) expect(names.get(id)?.trim(), `${path}, nom ${id}`).toBeTruthy();
      expect(names.get(6), `${path}, nom PostScript`).toMatch(/^[!-~]{1,63}$/);
    }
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
