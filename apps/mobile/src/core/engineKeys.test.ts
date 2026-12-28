import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { ENGINE_KEYS, isEngineKey } from "./engineKeys";

const native = (path: string) => readFileSync(join(__dirname, "../../../../packages/core-native", path), "utf8");

describe("les clés du moteur", () => {
  it("s'ouvrent une à une, ou par famille quand elles finissent par « : »", () => {
    expect(isEngineKey("tentacle_token")).toBe(true);
    expect(isEngineKey("tentacle_token_autre")).toBe(false);
    expect(isEngineKey("tentacle_trailer_subtitle:0123")).toBe(true);
    expect(isEngineKey("tentacle_trailer_subtitle")).toBe(false);
  });

  it("toutes préfixées : une famille n'ouvre jamais tout le stockage", () => {
    for (const key of ENGINE_KEYS) expect(key).toMatch(/^tentacle_[a-z_]+:?$/);
  });

  it("ouvre la famille où le moteur range la place des rangées d'extension : fermée, cocher une rangée de l'accueil était refusé", () => {
    const rust = readFileSync(join(__dirname, "../../../../core/crates/tentacle-core/src/library/home/extension_rows_kept.rs"), "utf8");
    const name = rust.match(/const KEY: &str = "(\w+)"/)![1];
    expect(rust).toContain('format!("{KEY}:{user}")');
    expect(isEngineKey(`${name}:0123abcd`)).toBe(true);
  });

  it("suivent la même règle sur iOS et sur Android", () => {
    const swift = native("ios/TentacleStore.swift");
    expect(swift).toContain('$0 == key || ($0.hasSuffix(":") && key.hasPrefix($0))');
    expect(swift).not.toContain("engineKeys.contains(key)");
    const kotlin = native("android/src/main/java/com/tentacletv/core/TentacleStore.kt");
    expect(kotlin).toContain('key in engineKeys || engineKeys.any { it.endsWith(":") && key.startsWith(it) }');
    expect(kotlin).not.toContain("if (key !in engineKeys)");
  });
});
