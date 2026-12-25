import { existsSync, readFileSync } from "node:fs";
import { createServer, type IncomingMessage, type Server } from "node:http";
import type { AddressInfo } from "node:net";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { afterAll, describe, expect, it } from "vitest";
import { createCoreDoor, memoryHostStorage, type CoreHabit } from "@tentacle-tv/core";
import { JellyfinClient } from "../jellyfin";
import { provideCoreDoor } from "./coreDoorStore";
import { coreHostStorage, getCoreSession } from "./coreSession";
import { findJellyfinServer, loginDirect, logoutCore, startQuickConnect } from "./directConnection";

/**
 * La connexion directe de bout en bout : le VRAI cœur (WebAssembly dans Node)
 * face à un faux Jellyfin local qui répond comme le vrai. Ce que l'app relit
 * ensuite — les clés d'aujourd'hui, plus la marque du direct — est écrit par
 * le cœur dans le stockage de l'app.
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

const body = async (request: IncomingMessage): Promise<Record<string, unknown>> => {
  let text = "";
  for await (const chunk of request) text += String(chunk);
  return text ? (JSON.parse(text) as Record<string, unknown>) : {};
};

/** L'en-tête `MediaBrowser` des requêtes reçues, par chemin : qui parle, sous quelle identité, avec quel jeton. */
const seen = new Map<string, string>();

/** Un faux Jellyfin : identité publique, authentification par mot de passe, Quick Connect coupé, les vues du compte. */
function fakeJellyfin(): Server {
  return createServer((request, response) => {
    void (async () => {
      const path = (request.url ?? "").split("?")[0];
      seen.set(path, String(request.headers.authorization ?? request.headers["x-emby-authorization"] ?? ""));
      const send = (status: number, payload: unknown): void => {
        response.statusCode = status;
        response.setHeader("content-type", "application/json");
        response.end(JSON.stringify(payload));
      };
      if (path === "/System/Info/Public") return send(200, { Id: "serveur-de-test", Version: "10.11.0", ServerName: "Banc" });
      if (path === "/QuickConnect/Enabled") return send(200, false);
      if (path === "/Users/AuthenticateByName") {
        const { Username, Pw } = await body(request);
        if (Username !== "Knaoxtest" || Pw !== "mot-de-passe-de-test") return send(401, {});
        return send(200, { User: { Id: "u1", Name: "Knaoxtest", ServerId: "serveur-de-test", Policy: { IsAdministrator: false } }, AccessToken: "jeton-utilisateur-de-test", ServerId: "serveur-de-test" });
      }
      if (path === "/UserViews") {
        // Comme le vrai : sans le jeton du compte, rien.
        // La seule forme que Jellyfin 12 garde : `Authorization: MediaBrowser … Token="…"` — jamais `X-Emby-*`.
        if (!/Token="jeton-utilisateur-de-test"/.test(String(request.headers.authorization ?? "")) || request.headers["x-emby-token"]) return send(401, {});
        return send(200, { Items: [{ Id: "films", Name: "Films", CollectionType: "movies", Type: "CollectionFolder" }, { Id: "zik", Name: "Musique", CollectionType: "music", Type: "CollectionFolder" }] });
      }
      return send(path === "/Sessions/Logout" ? 204 : 404, {});
    })();
  });
}

let server: Server | null = null;
afterAll(() => {
  server?.close();
});

describe.skipIf(!built)("la connexion directe par le vrai cœur (WebAssembly dans Node)", () => {
  it("trouve le Jellyfin, refuse un mauvais mot de passe, ouvre la session, l'écrit pour l'app, puis la ferme", async () => {
    server = fakeJellyfin();
    await new Promise<void>((resolve) => server!.listen(0, "127.0.0.1", resolve));
    const baseUrl = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
    const disk = memoryHostStorage();
    const door = createCoreDoor(await wasmHabit(), {
      storage: coreHostStorage(disk),
      device: { platform: "tv", deviceName: "Apple TV", clientName: "Tentacle TV - TV", appVersion: "1.20.0" },
    });
    expect(await provideCoreDoor(door)).toBe(door);

    expect(await findJellyfinServer(baseUrl)).toEqual({ ok: true, data: { baseUrl, serverName: "Banc", version: "10.11.0" } });
    expect((await findJellyfinServer("http://127.0.0.1:1")).ok).toBe(false);

    expect(await loginDirect(baseUrl, "Knaoxtest", "pas-le-bon")).toEqual({ ok: false, code: "invalid_credentials" });
    expect(disk.entries().tentacle_user).toBeUndefined();

    const opened = await loginDirect(baseUrl, "Knaoxtest", "mot-de-passe-de-test");
    // En direct : Jellyfin et le cœur seul — jamais le serveur Tentacle.
    expect(opened).toMatchObject({ ok: true, data: { mode: "direct", userId: "u1", userName: "Knaoxtest", serverUrl: baseUrl, providers: ["jellyfin", "local"] } });
    // Ni le jeton ni le mot de passe ne reviennent par la porte.
    expect(JSON.stringify(opened)).not.toMatch(/jeton-utilisateur-de-test|mot-de-passe-de-test/);
    expect(getCoreSession()?.mode).toBe("direct");

    // Ce que l'app relira : les clés d'aujourd'hui, et la marque du direct.
    const written = disk.entries();
    expect(written.tentacle_token).toBe("jeton-utilisateur-de-test");
    expect(JSON.parse(written.tentacle_user ?? "{}")).toMatchObject({ Id: "u1", Name: "Knaoxtest" });
    expect(JSON.parse(written.tentacle_direct_session ?? "{}")).toMatchObject({ baseUrl, serverId: "serveur-de-test" });
    expect(written.tentacle_server_url).toBeUndefined();
    expect(JSON.stringify(written)).not.toContain("mot-de-passe-de-test");

    // LE PONT DE TRANSITION : le client Jellyfin de l'app, monté comme le fait le mobile (l'adresse de la marque,
    // le jeton du stockage, l'identité d'appareil que le cœur a présentée), parle à Jellyfin LUI-MÊME — aucun
    // `/api/jellyfin`, et la même identité que celle de la connexion (le jeton y est lié).
    const mark = JSON.parse(written.tentacle_direct_session ?? "{}") as { baseUrl: string; deviceId: string };
    const appStorage = new Map(Object.entries(written));
    const client = new JellyfinClient(
      mark.baseUrl,
      { getItem: (key) => appStorage.get(key) ?? null, setItem: (key, value) => void appStorage.set(key, value), removeItem: (key) => void appStorage.delete(key) },
      { randomUUID: () => "graine-du-client" },
      "Apple TV",
      "Tentacle TV - TV",
      "1.20.0",
    );
    client.setAccessToken(appStorage.get("tentacle_token") ?? null);
    client.adoptJellyfinDeviceId(mark.deviceId);
    // Les bibliothèques : films et séries seulement — le tri que faisait le mandataire.
    expect(await client.fetch<{ Items: Array<{ Id: string }> }>("/UserViews?userId=u1")).toEqual({
      Items: [{ Id: "films", Name: "Films", CollectionType: "movies", Type: "CollectionFolder" }],
      TotalRecordCount: 1,
    });
    const deviceOf = (header: string | undefined): string | undefined => /DeviceId="([^"]+)"/.exec(header ?? "")?.[1];
    expect(deviceOf(seen.get("/UserViews"))).toBe(mark.deviceId);
    expect(deviceOf(seen.get("/UserViews"))).toBe(deviceOf(seen.get("/Users/AuthenticateByName")));
    // Les adresses que le lecteur et les images demandent : chez Jellyfin, pas chez un serveur Tentacle.
    expect(client.getImageUrl("i1", "Primary")).toMatch(new RegExp(`^${baseUrl}/Items/i1/Images/Primary`));
    expect(client.getStreamUrl("i1")).toBe(`${baseUrl}/Videos/i1/stream?Static=true&ApiKey=jeton-utilisateur-de-test`);

    // Ce Jellyfin n'autorise pas Quick Connect : un refus, pas une erreur.
    expect(await startQuickConnect(baseUrl)).toEqual({ ok: false, code: "quick_connect_disabled" });

    expect((await logoutCore()).ok).toBe(true);
    expect(getCoreSession()).toBeNull();
    const after = disk.entries();
    expect([after.tentacle_token, after.tentacle_user, after.tentacle_direct_session]).toEqual([undefined, undefined, undefined]);
    await provideCoreDoor(null);
  });
});
