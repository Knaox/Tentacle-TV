import { existsSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { describe, expect, it } from "vitest";
import { createCoreDoor, type CoreHabit } from "@tentacle-tv/core";
import { resolveServerCapabilities, type ServerCapabilitiesSource } from "@tentacle-tv/shared";
import { serverCapabilitiesOrigin, settledServerCapabilities } from "./coreCapabilities";
import { provideCoreDoor } from "./coreDoorStore";

/**
 * De bout en bout, avec le VRAI cœur : le module WebAssembly chargé par Node
 * (`core/tools/build-wasm.sh`), derrière la même porte que les applications.
 * Les entrées sont celles de la parité (`core/parity/capabilities/`) : pour
 * chacune, la lecture d'api-client vient du cœur et vaut la règle TypeScript.
 *
 * Le module ne se commite pas : sans lui (poste sans chaîne Rust), le test est
 * sauté — la parité des règles reste tenue par les tests du cœur et de shared.
 */
const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../../../..");
const WASM_DIR = resolve(ROOT, "packages/core/dist/wasm");
const built = existsSync(resolve(WASM_DIR, "tentacle_core_bg.wasm"));

interface WasmGlue {
  default(input: { module_or_path: BufferSource }): Promise<unknown>;
  start(configJson: string): Promise<number>;
  dispatch(intentJson: string): Promise<string>;
  subscribe(listener: (eventJson: string) => void): void;
}

async function wasmHabit(): Promise<CoreHabit> {
  const glue = (await import(/* @vite-ignore */ pathToFileURL(resolve(WASM_DIR, "tentacle_core.js")).href)) as WasmGlue;
  await glue.default({ module_or_path: readFileSync(resolve(WASM_DIR, "tentacle_core_bg.wasm")) });
  return { start: (config) => glue.start(config), dispatch: (intent) => glue.dispatch(intent), subscribe: (listener) => glue.subscribe(listener) };
}

describe.skipIf(!built)("les capacités par le vrai cœur (WebAssembly dans Node)", () => {
  it("chaque cas de la parité est tranché par le cœur, et vaut la règle TypeScript", async () => {
    const door = await provideCoreDoor(createCoreDoor(await wasmHabit()));
    expect(door).not.toBeNull();

    const file = JSON.parse(readFileSync(resolve(ROOT, "core/parity/capabilities/resolve.cases.json"), "utf8")) as {
      cases: Array<{ name: string; input: unknown }>;
    };
    expect(file.cases.length).toBeGreaterThan(20);
    let decidedByCore = 0;
    for (const { name, input } of file.cases) {
      const source = input as ServerCapabilitiesSource | null | undefined;
      const fromCore = await settledServerCapabilities(source);
      expect([...fromCore], name).toEqual([...resolveServerCapabilities(source)]);
      // Une entrée qui n'est pas un objet n'a rien à demander au cœur : aucune capacité.
      if (typeof source === "object" && source !== null) {
        expect(serverCapabilitiesOrigin(source), name).toBe("core");
        decidedByCore++;
      }
    }
    expect(decidedByCore).toBeGreaterThan(20);
    await provideCoreDoor(null);
  });
});
