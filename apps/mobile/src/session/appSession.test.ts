import { beforeEach, describe, expect, it, vi } from "vitest";
import type { SessionChange } from "./appSession";

const USER = JSON.stringify({ Id: "u1", Name: "Knaoxtest" });
const keys = new Map<string, string>();
const storage = { getItem: (key: string) => keys.get(key) ?? null };
const put = (entries: Record<string, string | null>): void => {
  for (const [key, value] of Object.entries(entries)) {
    if (value === null) keys.delete(key);
    else keys.set(key, value);
  }
};
const SERVER = { tentacle_server_url: "https://tv.example", tentacle_token: "jeton", tentacle_user: USER };
const mark = (baseUrl: string): string => JSON.stringify({ baseUrl, serverId: "s", deviceId: "d1" });

beforeEach(() => {
  vi.resetModules();
  keys.clear();
});

const load = () => import("./appSession");

describe("la session relue des clés", () => {
  it("par un serveur, en direct, ou personne", async () => {
    const { readAppSession } = await load();
    expect(readAppSession(storage)).toMatchObject({ mode: null, serverUrl: null });
    put(SERVER);
    expect(readAppSession(storage)).toEqual({ mode: "server", serverUrl: "https://tv.example", jellyfinUrl: null, deviceId: null, token: "jeton", userId: "u1" });
    // En direct, l'adresse d'un serveur quitté peut être restée : elle ne compte pas.
    put({ tentacle_direct_session: mark("https://jf.example") });
    expect(readAppSession(storage)).toEqual({ mode: "direct", serverUrl: null, jellyfinUrl: "https://jf.example", deviceId: "d1", token: "jeton", userId: "u1" });
  });

  it("un jeton sans compte (réinstallation iOS), un compte sans jeton, un compte illisible : personne, le serveur reste", async () => {
    const { readAppSession } = await load();
    for (const broken of [{ tentacle_user: null }, { tentacle_token: null }, { tentacle_user: '{"Name":"sans Id"}' }]) {
      put({ ...SERVER, ...broken });
      expect(readAppSession(storage)).toMatchObject({ mode: null, serverUrl: "https://tv.example", token: null, userId: null });
    }
  });

  it("le moteur fait foi : une marque du direct qui ne vaut plus, une session qu'il ne sait pas ouvrir", async () => {
    const { readAppSession } = await load();
    put({ ...SERVER, tentacle_direct_session: mark("https://jf.example") });
    expect(readAppSession(storage, "server")).toMatchObject({ mode: "server", jellyfinUrl: null });
    expect(readAppSession(storage, null)).toMatchObject({ mode: null, token: null, serverUrl: "https://tv.example" });
  });

  it("une marque illisible n'est pas une session directe", async () => {
    const { parseDirectMark } = await load();
    for (const raw of [null, "", "pas du json", "{}", "null", '{"baseUrl":""}', '{"baseUrl":42}']) expect(parseDirectMark(raw)).toBeNull();
  });
});

describe("ce qui change se dit une fois", () => {
  it("d'un serveur Tentacle au direct, app ouverte : une autre identité, puis plus rien", async () => {
    const { onSessionChange, openAppSession, syncAppSession, getSessionEpoch, subscribeAppSession } = await load();
    put(SERVER);
    const changes: SessionChange[] = [];
    onSessionChange((change) => changes.push(change));
    openAppSession(storage);
    expect(changes).toEqual([]);
    const epoch = getSessionEpoch();
    let shown = 0;
    subscribeAppSession(() => void (shown += 1));
    syncAppSession({ engineMode: "server" });
    expect([changes.length, shown, getSessionEpoch()]).toEqual([0, 0, epoch]);

    put({ tentacle_token: "jeton-direct", tentacle_direct_session: mark("https://jf.example") });
    syncAppSession({ engineMode: "direct" });
    expect(changes).toHaveLength(1);
    expect(changes[0]).toMatchObject({ identity: true, token: true, previous: { mode: "server" }, session: { mode: "direct", jellyfinUrl: "https://jf.example" } });
    expect([shown, getSessionEpoch()]).toEqual([1, epoch + 1]);
    syncAppSession();
    expect(changes).toHaveLength(1);
  });

  it("un jeton neuf pour le même compte n'est pas une autre identité ; une déconnexion, si", async () => {
    const { onSessionChange, openAppSession, syncAppSession } = await load();
    put(SERVER);
    openAppSession(storage);
    const changes: SessionChange[] = [];
    onSessionChange((change) => changes.push(change));
    put({ tentacle_token: "jeton-2" });
    syncAppSession();
    put({ tentacle_token: null, tentacle_user: null });
    syncAppSession({ engineMode: null });
    expect(changes.map(({ identity, token }) => [identity, token])).toEqual([[false, true], [true, true]]);
    expect(changes[1]!.session).toMatchObject({ mode: null, serverUrl: "https://tv.example" });
  });
});
