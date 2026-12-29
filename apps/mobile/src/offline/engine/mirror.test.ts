import { beforeEach, describe, expect, it, vi } from "vitest";

const asked = vi.hoisted(() => ({ entries: [] as unknown[], account: "compte" as string | null, reads: 0, wait: null as Promise<void> | null, told: [] as unknown[], settled: {} }));

vi.mock("./askOffline", () => ({
  askOffline: async (intent: { type: string }) => {
    if (intent.type === "list") {
      asked.reads += 1;
      await asked.wait;
      return asked.entries;
    }
    if (intent.type === "diskUsage") return 42;
    if (intent.type === "transferSettings") return SETTINGS;
    if (intent.type === "setTransferSettings") {
      asked.told.push(intent);
      return { ...SETTINGS, ...asked.settled };
    }
    if (intent.type === "onDevice") return { items: [{ itemId: "film", state: "complete" }], groups: [{ id: "serie", kept: 2, active: 0 }] };
    return { account: asked.account, pending: 0 };
  },
}));

const SETTINGS = { wifiOnly: false, background: true, cellularAccepted: false, waits: null };
const { changeTransfers, entriesOf, onTransfersChanged, refreshMirror, transferSettings, usedBytes } = await import("./mirror");

beforeEach(async () => {
  Object.assign(asked, { entries: [{ id: 1 }], account: "compte", reads: 0, wait: null, told: [], settled: {} });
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

  it("un réglage touché se montre tout de suite, puis tel que le moteur le rend", async () => {
    const seen: (boolean | undefined)[] = [];
    const off = onTransfersChanged(() => seen.push(transferSettings()?.wifiOnly));
    asked.settled = { wifiOnly: true };
    changeTransfers({ wifiOnly: true });
    expect(transferSettings()?.wifiOnly).toBe(true);
    await Promise.resolve();
    // Le moteur n'a pas voulu : c'est lui qui a raison.
    asked.settled = { wifiOnly: true };
    changeTransfers({ wifiOnly: false });
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(transferSettings()?.wifiOnly).toBe(true);
    expect(seen).toEqual([true, false, true]);
    expect(asked.told).toEqual([
      { domain: "offline", type: "setTransferSettings", wifiOnly: true },
      { domain: "offline", type: "setTransferSettings", wifiOnly: false },
    ]);
    off();
  });
});
