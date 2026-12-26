import { beforeEach, describe, expect, it, vi } from "vitest";
import type { PullRequest } from "../expoTransferDriver";

const env = vi.hoisted(() => ({
  reports: [] as Array<{ type: string } & Record<string, unknown>>,
  pull: null as ((request: PullRequest) => Promise<unknown>) | null,
  finalize: "done" as string,
}));

vi.mock("./askOffline", () => ({ askOfflineNow: async (intent: never) => void env.reports.push(intent) }));
vi.mock("../expoTransferDriver", () => ({ pullToPart: (request: PullRequest) => env.pull!(request) }));
vi.mock("../../../modules/offline-storage", () => ({ finalizeMp4: async () => env.finalize }));
vi.mock("../../../modules/offline-storage/publicLog", () => ({ publicLog: () => undefined }));

const { finalizeTransfer, signalTransfer, startTransfer } = await import("./transferPilot");

const request = { url: "u", headers: {}, partPath: "file:///m/a.part", resumeFrom: 0, forgetResumeState: false };
const flush = () => new Promise((resolve) => setTimeout(resolve, 0));

beforeEach(() => {
  env.reports = [];
});

describe("le pilote des transferts", () => {
  it("rapporte les octets sans noyer le moteur, le total une fois, puis la fin", async () => {
    env.pull = async (asked) => {
      for (const bytes of [1, 2, 3]) asked.onBytes(bytes);
      asked.onTotal(10);
      asked.onTotal(10);
      return { kind: "done", status: 200, retryAfter: null };
    };
    startTransfer({ type: "transfer", fileId: 7, request });
    await flush();
    expect(env.reports.map((said) => said.type)).toEqual(["driverBytes", "driverTotal", "driverOutcome"]);
    expect(env.reports.at(-1)).toMatchObject({ fileId: 7, outcome: { kind: "done", status: 200 } });
  });

  it("une bascule du moteur atteint le transfert en vol, et lui seul", async () => {
    const seen: string[] = [];
    env.pull = (asked) => new Promise((resolve) => {
      asked.signal.subscribe(() => {
        seen.push(asked.partPath);
        resolve({ kind: "paused", bytesKnown: 5 });
      });
    });
    startTransfer({ type: "transfer", fileId: 1, request });
    startTransfer({ type: "transfer", fileId: 2, request: { ...request, partPath: "file:///m/b.part" } });
    signalTransfer({ type: "signal", fileId: 2, flags: { pause: true, cancel: false } });
    await flush();
    expect(seen).toEqual(["file:///m/b.part"]);
    expect(env.reports).toEqual([{ domain: "offline", type: "driverOutcome", fileId: 2, outcome: { kind: "paused", bytesKnown: 5 } }]);
  });

  it("un pilote qui lève le dit : le moteur n'attend jamais dans le vide", async () => {
    env.pull = () => Promise.reject(new Error("coupé net"));
    startTransfer({ type: "transfer", fileId: 3, request });
    await flush();
    expect(env.reports).toEqual([{ domain: "offline", type: "driverOutcome", fileId: 3, outcome: { kind: "threw" } }]);
  });

  it.each([["done", "ok"], ["unavailable", "ok"], ["unusable", "unusable"], ["noaudio", "noaudio"], ["failed", "failed"]])(
    "une finalisation « %s » se dit « %s »",
    async (outcome, verdict) => {
      env.finalize = outcome;
      finalizeTransfer({ type: "finalize", fileId: 4, path: "p", variant: "light", relPath: "r" });
      await flush();
      expect(env.reports).toEqual([{ domain: "offline", type: "finalized", fileId: 4, verdict }]);
    },
  );
});
