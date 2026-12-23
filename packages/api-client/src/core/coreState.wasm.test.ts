import { existsSync, readFileSync } from "node:fs";
import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { afterAll, describe, expect, it } from "vitest";
import { createCoreDoor, memoryHostStorage, type CoreHabit } from "@tentacle-tv/core";
import { provideCoreDoor } from "./coreDoorStore";
import { getCoreFeatures } from "./coreFeatures";
import { coreHostStorage, getCoreSession, sessionKeyWritten, startCoreSession } from "./coreSession";

/**
 * De bout en bout, avec le VRAI cœur (WebAssembly dans Node) et un faux
 * serveur Tentacle local : le cœur relit la session que l'app a écrite sous
 * les clés d'aujourd'hui, interroge `/api/config` avec le jeton de l'app,
 * établit l'état de ses fonctions, et suit la déconnexion écrite par l'app.
 *
 * Sans le module (`core/tools/build-wasm.sh`, jamais commité) le test est sauté.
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

const until = async (condition: () => boolean, timeoutMs = 5_000): Promise<boolean> => {
  const deadline = Date.now() + timeoutMs;
  while (!condition() && Date.now() < deadline) await new Promise((resolve) => setTimeout(resolve, 10));
  return condition();
};

let server: Server | null = null;
afterAll(() => {
  server?.close();
});

describe.skipIf(!built)("la session et les fonctions par le vrai cœur (WebAssembly dans Node)", () => {
  it("relit la session de l'app, interroge le serveur avec son jeton, puis suit sa déconnexion", async () => {
    const calls: Array<{ path: string; authorized: boolean }> = [];
    server = createServer((request, response) => {
      calls.push({ path: request.url ?? "", authorized: request.headers.authorization === "Bearer jeton-de-test" });
      response.setHeader("content-type", "application/json");
      response.end(JSON.stringify({ version: "1.43.0", capabilities: ["trailers.preview", "reco.trending"] }));
    });
    await new Promise<void>((resolve) => server!.listen(0, "127.0.0.1", resolve));
    const serverUrl = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;

    // Le stockage de l'app, sous les clés et les formats d'aujourd'hui ; ses écritures préviennent le cœur.
    const disk = memoryHostStorage({
      tentacle_user: JSON.stringify({ Id: "u1", Name: "Knaoxtest", Policy: { IsAdministrator: false } }),
      tentacle_token: "jeton-de-test",
      tentacle_server_url: serverUrl,
    });
    const appStorage = {
      getItem: disk.getItem,
      setItem: (key: string, value: string) => (disk.setItem(key, value), sessionKeyWritten(key)),
      removeItem: (key: string) => (disk.removeItem(key), sessionKeyWritten(key)),
    };
    const door = createCoreDoor(await wasmHabit(), {
      storage: coreHostStorage(appStorage),
      device: { platform: "mobile", deviceName: "Tentacle-iOS", clientName: "Tentacle TV - Mobile", appVersion: "1.34.0" },
    });
    expect(await provideCoreDoor(door)).toBe(door);

    const session = await startCoreSession({ language: "fr" });
    expect(session).toMatchObject({ mode: "server", userId: "u1", userName: "Knaoxtest", isAdmin: false, serverUrl });
    expect(session?.providers).toEqual(expect.arrayContaining(["jellyfin", "tentacle"]));
    // Le jeton ne sort jamais par la porte.
    expect(JSON.stringify(session)).not.toContain("jeton-de-test");

    // Le cœur a demandé la configuration du serveur, avec le jeton de l'app : l'état est établi.
    expect(await until(() => getCoreFeatures().settled)).toBe(true);
    expect(calls).toContainEqual({ path: "/api/config", authorized: true });

    // L'app se déconnecte (elle efface ses clés) : le cœur relit, il n'y a plus de session.
    appStorage.removeItem("tentacle_token");
    appStorage.removeItem("tentacle_user");
    expect(await until(() => getCoreSession() === null)).toBe(true);
    expect(getCoreFeatures().settled).toBe(true);
    await provideCoreDoor(null);
  });
});
