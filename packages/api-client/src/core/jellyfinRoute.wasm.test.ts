import { existsSync, readFileSync } from "node:fs";
import { createServer, type IncomingMessage, type Server, type ServerResponse } from "node:http";
import type { AddressInfo } from "node:net";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { afterAll, describe, expect, it } from "vitest";
import { createCoreDoor, memoryHostStorage, type CoreHabit } from "@tentacle-tv/core";
import { JellyfinClient } from "../jellyfin";
import { provideCoreDoor } from "./coreDoorStore";
import { coreHostStorage, startCoreSession } from "./coreSession";
import { getJellyfinRoute } from "./jellyfinRoute";

/**
 * LE ROUTAGE de bout en bout : le VRAI cœur (WebAssembly dans Node), un faux
 * serveur Tentacle qui publie l'adresse de son Jellyfin, un faux Jellyfin. Le
 * cœur sonde, choisit le direct ; le client Jellyfin de l'app (monté sur le
 * relais, comme aujourd'hui) l'APPLIQUE ; Jellyfin se tait : le relais reprend
 * la requête, et le cœur l'apprend.
 *
 * Sans le module (`core/tools/build-wasm.sh`, jamais commité) le test est sauté.
 */
const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../../../..");
const WASM_DIR = resolve(ROOT, "packages/core/dist/wasm");
const built = existsSync(resolve(WASM_DIR, "tentacle_core_bg.wasm"));
const TOKEN = "jeton-utilisateur-de-test";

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

type Handler = (path: string, request: IncomingMessage) => unknown;
const send = (response: ServerResponse, status: number, payload: unknown): void => {
  response.statusCode = status;
  response.setHeader("content-type", "application/json");
  response.end(JSON.stringify(payload));
};
async function serve(handler: Handler): Promise<{ server: Server; url: string }> {
  const server = createServer((request, response) => {
    const answer = handler((request.url ?? "").split("?")[0], request);
    return answer === undefined ? send(response, 404, {}) : send(response, 200, answer);
  });
  await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
  return { server, url: `http://127.0.0.1:${(server.address() as AddressInfo).port}` };
}

const servers: Server[] = [];
afterAll(() => {
  for (const server of servers) if (server.listening) server.close();
});

async function until(check: () => boolean): Promise<void> {
  for (let tries = 0; tries < 200 && !check(); tries += 1) await new Promise((done) => setTimeout(done, 25));
  expect(check()).toBe(true);
}

describe.skipIf(!built)("la route vers Jellyfin par le vrai cœur (WebAssembly dans Node)", () => {
  it("avec un serveur : Jellyfin en direct quand il répond, le relais aussitôt quand il se tait", async () => {
    const authorizations: string[] = [];
    const jellyfin = await serve((path, request) => {
      if (path === "/System/Info/Public") return { Id: "serveur-de-test", Version: "10.11.0" };
      const authorization = String(request.headers.authorization ?? "");
      if (path === "/Users/Me" && authorization.includes(`Token="${TOKEN}"`)) {
        return { Id: "u1", Name: "Knaoxtest", Policy: { IsAdministrator: false, EnableAllFolders: true } };
      }
      if (path === "/Items") return (authorizations.push(authorization), { Items: ["direct"] });
      return undefined;
    });
    const tentacle = await serve((path) => {
      if (path === "/api/config") {
        return { version: "1.50.0", capabilities: [], addresses: { local: { tentacle: null, jellyfin: jellyfin.url }, public: { tentacle: null, jellyfin: null } } };
      }
      return path === "/api/jellyfin/Items" ? { Items: ["relais"] } : undefined;
    });
    servers.push(jellyfin.server, tentacle.server);

    // Une session ouverte par le serveur, comme le mobile l'écrit aujourd'hui.
    const disk = memoryHostStorage();
    disk.setItem("tentacle_device_id", "graine-de-test");
    disk.setItem("tentacle_token", TOKEN);
    disk.setItem("tentacle_user", JSON.stringify({ Id: "u1", Name: "Knaoxtest", ServerId: "serveur-de-test" }));
    disk.setItem("tentacle_server_url", tentacle.url);
    const door = createCoreDoor(await wasmHabit(), {
      storage: coreHostStorage(disk),
      device: { platform: "mobile", deviceName: "Tentacle-iOS", clientName: "Tentacle TV - Mobile", appVersion: "1.40.0" },
    });
    expect(await provideCoreDoor(door)).toBe(door);
    await startCoreSession();
    await until(() => getJellyfinRoute()?.reason === "reachable");
    expect(getJellyfinRoute()).toMatchObject({ kind: "direct", baseUrl: jellyfin.url, relayUrl: `${tentacle.url}/api/jellyfin` });

    // Le client de l'app reste monté sur le relais : c'est le cœur qui l'envoie chez Jellyfin.
    const memory = new Map<string, string>(Object.entries(disk.entries()));
    const client = new JellyfinClient(
      `${tentacle.url}/api/jellyfin`,
      { getItem: (key) => memory.get(key) ?? null, setItem: (key, value) => void memory.set(key, value), removeItem: (key) => void memory.delete(key) },
      { randomUUID: () => "graine-du-client" },
      "Tentacle-iOS",
      "Tentacle TV - Mobile",
      "1.40.0",
    );
    client.setAccessToken(TOKEN);
    expect(await client.fetch<{ Items: string[] }>("/Items")).toEqual({ Items: ["direct"] });
    expect(authorizations[0]).toMatch(/^MediaBrowser .*Token="jeton-utilisateur-de-test"/);

    // Jellyfin se tait : la requête repart par le relais, et le cœur le sait.
    jellyfin.server.closeAllConnections();
    await new Promise<void>((done) => jellyfin.server.close(() => done()));
    expect(await client.fetch<{ Items: string[] }>("/Items")).toEqual({ Items: ["relais"] });
    await until(() => getJellyfinRoute()?.reason === "directFailed");
    expect(getJellyfinRoute()?.kind).toBe("relay");
    await provideCoreDoor(null);
  });
});
