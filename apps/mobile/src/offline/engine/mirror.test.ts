import { beforeEach, describe, expect, it, vi } from "vitest";

const asked = vi.hoisted(() => ({ entries: [] as unknown[], account: "compte" as string | null, reads: 0, wait: null as Promise<void> | null, told: [] as unknown[] }));

vi.mock("./askOffline", () => ({
  askOffline: async (intent: { type: string }) => {
    if (intent.type === "list") {
      asked.reads += 1;
      await asked.wait;
      return asked.entries;
    }
    if (intent.type === "diskUsage") return 42;
    if (intent.type === "settingsAll") return { wifi_only: "0" };
    if (intent.type === "onDevice") return { items: [{ itemId: "film", state: "complete" }], groups: [{ id: "serie", kept: 2, active: 0 }] };
    return { account: asked.account, pending: 0 };
  },
  tellOffline: (intent: unknown) => asked.told.push(intent),
}));

const { entriesOf, loadSettings, refreshMirror, removeSetting, settingOf, usedBytes, writeSetting } = await import("./mirror");

beforeEach(async () => {
  Object.assign(asked, { entries: [{ id: 1 }], account: "compte", reads: 0, wait: null, told: [] });
  await refreshMirror();
  asked.reads = 0;
});

describe("le reflet du moteur", () => {
  it("rend la liste du compte de l'appareil, et rien à un profil", () => {
    expect(entriesOf("compte")).toEqual([{ id: 1 }]);
    expect(entriesOf("profil")).toEqual([]);
    expect(usedBytes()).toBe(42);
  });

  it("un changement annoncé pendant une relecture en fait une autre derrière : la dernière liste gagne", async () => {
    let release = (): void => undefined;
    asked.wait = new Promise<void>((resolve) => { release = resolve; });
    const first = refreshMirror();
    const second = refreshMirror();
    void refreshMirror();
    asked.entries = [{ id: 2 }];
    release();
    await Promise.all([first, second]);
    expect(asked.reads).toBe(2);
    expect(entriesOf("compte")).toEqual([{ id: 2 }]);
  });

  it("les réglages se lisent tout de suite, et partent au moteur quand ils changent", async () => {
    await loadSettings();
    expect(settingOf("wifi_only")).toBe("0");
    writeSetting("wifi_only", "1");
    expect(settingOf("wifi_only")).toBe("1");
    removeSetting("wifi_only");
    removeSetting("jamais_ecrit");
    expect(settingOf("wifi_only")).toBeNull();
    expect(asked.told).toEqual([
      { domain: "offline", type: "settingSet", key: "wifi_only", value: "1" },
      { domain: "offline", type: "settingRemove", key: "wifi_only" },
    ]);
  });
});
