import { beforeEach, describe, expect, it, vi } from "vitest";

const disk = vi.hoisted(() => new Map<string, string>());
/** Faux : l'app est tuée avant que l'écriture n'atteigne AsyncStorage. */
const drive = vi.hoisted(() => ({ writes: true }));
vi.mock("@react-native-async-storage/async-storage", () => ({
  default: {
    getAllKeys: async () => [...disk.keys()],
    getItem: async (key: string) => disk.get(key) ?? null,
    setItem: async (key: string, value: string) => (drive.writes ? void disk.set(key, value) : new Promise(() => {})),
    removeItem: async (key: string) => (drive.writes ? void disk.delete(key) : new Promise(() => {})),
    multiRemove: async (keys: string[]) => { if (drive.writes) for (const key of keys) disk.delete(key); },
    multiGet: async (keys: string[]) => keys.map((key) => [key, disk.get(key) ?? null]),
    clear: async () => disk.clear(),
  },
}));
vi.mock("@tentacle-tv/core-native", () => ({ nativeStore: () => null }));

import { fakeNativeStore, type FakeNativeStore } from "./fakeNativeStore";
import { RNStorageAdapter } from "./RNStorageAdapter";

const settle = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));

/** L'app est relancée : mémoire neuve, mêmes rangements. */
async function launch(native: FakeNativeStore): Promise<RNStorageAdapter> {
  const storage = new RNStorageAdapter(native);
  await storage.hydrate();
  await settle();
  return storage;
}

/** Ce que laisse la 1.40.1 : AsyncStorage et le trousseau, rien d'autre. */
function version1401(native: FakeNativeStore): void {
  for (const [key, value] of Object.entries({
    tentacle_install_marker: "1",
    tentacle_server_url: "https://tv.example",
    tentacle_user: '{"Id":"u1","Name":"Knaoxtest"}',
    tentacle_device_id: "graine",
    tentacle_theme_mode: "dark",
    tentacle_sub_scale: "120",
    tentacle_watchlist_view: "grid",
    tentacle_query_cache_v1: "x".repeat(5000),
    tentacle_clef_dynamique: "gardée",
    sans_rapport: "?",
  })) disk.set(key, value);
  native.secrets.set("tentacle_token", "jeton");
  native.secrets.set("tentacle_credentials", '{"username":"a","password":"b"}');
}

beforeEach(() => {
  disk.clear();
  drive.writes = true;
});

describe("la mise à jour depuis la 1.40.1", () => {
  it("reprend la session, les réglages et les secrets ; la copie native se remplit de tout ce que l'app garde", async () => {
    const native = fakeNativeStore();
    version1401(native);
    const before = new Map(disk);
    const storage = await launch(native);
    expect(storage.getItem("tentacle_token")).toBe("jeton");
    expect(storage.getItem("tentacle_user")).toContain("Knaoxtest");
    expect(storage.getItem("tentacle_sub_scale")).toBe("120");
    const { filled, values, pending } = native.snapshot();
    expect(filled).toBe(true);
    expect(values).toMatchObject({ tentacle_user: '{"Id":"u1","Name":"Knaoxtest"}', tentacle_clef_dynamique: "gardée" });
    expect(Object.keys(values)).not.toEqual(expect.arrayContaining(["tentacle_query_cache_v1"]));
    expect(values.sans_rapport).toBeUndefined();
    expect(JSON.stringify(values)).not.toContain("jeton");
    expect(pending).toEqual({});
    // AsyncStorage n'a pas bougé : l'ancienne app y retrouve tout. Sauf le cache des écrans d'avant, que plus rien ne lit.
    expect(disk.has("tentacle_query_cache_v1")).toBe(false);
    before.delete("tentacle_query_cache_v1");
    expect(disk).toEqual(before);
  });

  it("app tuée pendant la copie, copie abîmée : elle se refait au lancement suivant", async () => {
    for (const native of [fakeNativeStore(), fakeNativeStore({ filled: false, values: { tentacle_user: "débris" } })]) {
      disk.clear();
      version1401(native);
      const storage = await launch(native);
      expect(storage.getItem("tentacle_user")).toContain("Knaoxtest");
      expect(native.get("tentacle_user")).toContain("Knaoxtest");
    }
  });

  it("retour à la 1.40.1, puis de nouveau la version récente : ce que l'ancienne a changé est repris", async () => {
    const native = fakeNativeStore();
    version1401(native);
    await launch(native);
    native.awake = false;
    native.engineWrites("tentacle_user", "écrit pendant que le JavaScript dormait");
    // L'ancienne app : elle ne connaît qu'AsyncStorage et le trousseau.
    disk.set("tentacle_user", '{"Id":"u2","Name":"Autre"}');
    disk.set("tentacle_theme_mode", "light");
    disk.delete("tentacle_sub_scale");
    const storage = await launch(native);
    expect(storage.getItem("tentacle_user")).toContain("Autre");
    expect(storage.getItem("tentacle_theme_mode")).toBe("light");
    expect(storage.getItem("tentacle_sub_scale")).toBeNull();
    expect(native.snapshot().pending).toEqual({});
  });
});

describe("un seul maître par clé", () => {
  it("ce que le moteur écrit arrive en mémoire, puis dans AsyncStorage ; un secret, jamais", async () => {
    const native = fakeNativeStore();
    version1401(native);
    const storage = await launch(native);
    const seen: string[] = [];
    storage.onWrite((key) => seen.push(key));
    native.engineWrites("tentacle_token", "jeton-2");
    native.engineWrites("tentacle_user", '{"Id":"u2"}');
    native.engineWrites("tentacle_server_url", null);
    await settle();
    expect(seen).toEqual(["tentacle_token", "tentacle_user", "tentacle_server_url"]);
    expect([storage.getItem("tentacle_token"), storage.getItem("tentacle_user"), storage.getItem("tentacle_server_url")]).toEqual(["jeton-2", '{"Id":"u2"}', null]);
    expect(disk.get("tentacle_user")).toBe('{"Id":"u2"}');
    expect(disk.has("tentacle_server_url")).toBe(false);
    expect(disk.has("tentacle_token")).toBe(false);
    expect(native.snapshot().pending).toEqual({});
  });

  it("le JavaScript n'écrit plus une clé de session, ni avant ni après le remplissage", async () => {
    const native = fakeNativeStore();
    version1401(native);
    const storage = new RNStorageAdapter(native);
    storage.setItem("tentacle_device_id", "graine provisoire");
    await storage.hydrate();
    storage.setItem("tentacle_token", "faux");
    storage.removeItem("tentacle_user");
    await settle();
    expect(storage.getItem("tentacle_device_id")).toBe("graine");
    expect(native.secrets.get("tentacle_token")).toBe("jeton");
    expect(disk.get("tentacle_user")).toContain("Knaoxtest");
  });

  it("ce que le JavaScript tient encore va partout, et le provisoire d'avant le remplissage cède au disque", async () => {
    const native = fakeNativeStore();
    version1401(native);
    const storage = new RNStorageAdapter(native);
    storage.setItem("tentacle_watchlist_view", "provisoire");
    storage.setItem("tentacle_octave_startup", "on");
    await storage.hydrate();
    storage.setItem("tentacle_octave_theme", "oui");
    await settle();
    expect(storage.getItem("tentacle_watchlist_view")).toBe("grid");
    for (const [key, value] of [["tentacle_octave_startup", "on"], ["tentacle_octave_theme", "oui"], ["tentacle_watchlist_view", "grid"]] as const) {
      expect([key, disk.get(key), native.get(key)]).toEqual([key, value, value]);
    }
  });
});

describe("app tuée, JavaScript endormi, téléphone verrouillé", () => {
  it("une écriture qu'AsyncStorage n'a pas eue se retrouve au lancement suivant", async () => {
    const native = fakeNativeStore();
    version1401(native);
    const storage = await launch(native);
    drive.writes = false;
    storage.setItem("tentacle_watchlist_view", "list");
    native.engineWrites("tentacle_user", '{"Id":"u2"}');
    await settle();
    expect(disk.get("tentacle_watchlist_view")).toBe("grid");
    drive.writes = true;
    const next = await launch(native);
    expect(next.getItem("tentacle_watchlist_view")).toBe("list");
    expect(next.getItem("tentacle_user")).toBe('{"Id":"u2"}');
    expect(disk.get("tentacle_watchlist_view")).toBe("list");
    expect(native.snapshot().pending).toEqual({});
  });

  it("`followEngine` remet la mémoire au pas sans attendre un évènement", async () => {
    const native = fakeNativeStore();
    version1401(native);
    const storage = await launch(native);
    native.awake = false;
    native.engineWrites("tentacle_token", null);
    native.engineWrites("tentacle_direct_session", "{}");
    storage.followEngine();
    expect(storage.getItem("tentacle_token")).toBeNull();
    expect(storage.getItem("tentacle_direct_session")).toBe("{}");
  });

  it("jeton illisible au lancement : il manque sans être tenu pour effacé, et revient au premier plan", async () => {
    const native = fakeNativeStore();
    version1401(native);
    native.locked = true;
    const storage = await launch(native);
    expect(storage.getItem("tentacle_token")).toBeNull();
    storage.followEngine();
    expect(native.secrets.get("tentacle_token")).toBe("jeton");
    expect(await storage.readMissingSecrets()).toBe(false);
    native.locked = false;
    expect(await storage.readMissingSecrets()).toBe(true);
    expect(storage.getItem("tentacle_token")).toBe("jeton");
    expect(await storage.readMissingSecrets()).toBe(false);
  });

  it("le jeton des toutes premières versions passe d'AsyncStorage au trousseau", async () => {
    const native = fakeNativeStore();
    version1401(native);
    native.secrets.clear();
    disk.set("tentacle_token", "ancien");
    const storage = await launch(native);
    expect(storage.getItem("tentacle_token")).toBe("ancien");
    expect(native.secrets.get("tentacle_token")).toBe("ancien");
    expect(disk.has("tentacle_token")).toBe(false);
  });
});

describe("l'installation neuve", () => {
  it("purge les secrets et le coffre du moteur, que le trousseau d'iOS a gardés", async () => {
    const native = fakeNativeStore();
    native.secrets.set("tentacle_token", "jeton d'avant");
    const storage = await launch(native);
    expect(storage.getItem("tentacle_token")).toBeNull();
    expect(native.secrets.size).toBe(0);
    expect(native.vaultCleared).toBe(1);
    // Vue une fois : plus jamais purgée, même sans serveur.
    native.secrets.set("tentacle_token", "neuf");
    await launch(native);
    expect(native.vaultCleared).toBe(1);
    expect(native.secrets.get("tentacle_token")).toBe("neuf");
  });

  it("une mise à jour ne purge rien", async () => {
    const native = fakeNativeStore();
    version1401(native);
    disk.delete("tentacle_install_marker");
    await launch(native);
    expect(native.vaultCleared).toBe(0);
  });

  it("« Vider le cache » efface tout, secrets et coffre compris", async () => {
    const native = fakeNativeStore();
    version1401(native);
    const storage = await launch(native);
    storage.clear();
    await settle();
    expect(storage.getItem("tentacle_theme_mode")).toBeNull();
    expect(disk.size).toBe(0);
    expect(native.snapshot().values).toEqual({});
    expect([native.secrets.size, native.vaultCleared]).toEqual([0, 1]);
  });
});
