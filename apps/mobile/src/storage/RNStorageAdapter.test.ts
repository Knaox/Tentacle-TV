import { describe, expect, it, vi } from "vitest";

const disk = vi.hoisted(() => new Map<string, string>());
vi.mock("@react-native-async-storage/async-storage", () => ({
  default: {
    getItem: async (key: string) => disk.get(key) ?? null,
    setItem: async (key: string, value: string) => void disk.set(key, value),
    removeItem: async (key: string) => void disk.delete(key),
    multiGet: async (keys: string[]) => keys.map((key) => [key, disk.get(key) ?? null]),
  },
}));

import { RNStorageAdapter } from "./RNStorageAdapter";

describe("RNStorageAdapter.onWrite", () => {
  it("dit chaque écriture et chaque effacement, la mémoire déjà à jour ; jamais la relecture du disque", async () => {
    disk.set("tentacle_server_url", "https://tv.example");
    const storage = new RNStorageAdapter();
    const seen: Array<[string, string | null]> = [];
    storage.onWrite((key) => seen.push([key, storage.getItem(key)]));
    await storage.hydrate();
    expect(seen).toEqual([]);
    storage.setItem("tentacle_user", "moi");
    storage.removeItem("tentacle_server_url");
    expect(seen).toEqual([["tentacle_user", "moi"], ["tentacle_server_url", null]]);
  });
});
