import { beforeEach, describe, expect, it, vi } from "vitest";
import type { OfflineLiveContent } from "@tentacle-tv/core/generated/OfflineLiveContent";
import type { OfflineLiveStep } from "@tentacle-tv/core/generated/OfflineLiveStep";

const env = vi.hoisted(() => ({
  /** Ce que le moteur répond, d'après ce qu'on lui demande. */
  step: (_ask: { shown: boolean; force: boolean }): OfflineLiveStep => ({ kind: "none", content: null }),
  asked: [] as Array<{ shown: boolean; force: boolean }>,
  live: true,
  changed: [] as Array<() => void>,
  appState: "active" as string,
  appListeners: [] as Array<(status: string) => void>,
  outcome: "shown" as string,
}));
const surface = vi.hoisted(() => ({
  available: vi.fn(() => true),
  show: vi.fn((_content: OfflineLiveContent, _texts: { status: string }) => Promise.resolve(env.outcome)),
  end: vi.fn(),
  holdTime: vi.fn(),
  releaseTime: vi.fn(),
}));

vi.mock("@tentacle-tv/shared", () => ({ i18n: { t: (key: string) => key } }));
vi.mock("react-native", () => ({
  AppState: {
    get currentState() {
      return env.appState;
    },
    addEventListener: (_event: string, listener: (status: string) => void) => {
      env.appListeners.push(listener);
      return { remove: () => undefined };
    },
  },
}));
vi.mock("../deviceSettings", () => ({ isLiveTransfers: () => env.live, subscribeDeviceSettings: () => () => undefined }));
vi.mock("../engine/askOffline", () => ({
  askOffline: (ask: { shown: boolean; force: boolean }) => {
    env.asked.push(ask);
    return Promise.resolve(env.step(ask));
  },
}));
vi.mock("../engineApi", () => ({ listOfflineEntries: () => [{ itemId: "item1", title: "Titre 1" }] }));
vi.mock("../engineRuntime", () => ({
  subscribeOfflineChanged: (listener: () => void) => {
    env.changed.push(listener);
    return () => undefined;
  },
  subscribeOfflineProgress: () => () => undefined,
}));
vi.mock("../entryTitle", () => ({ entryTitle: (entry: { title: string }) => entry.title }));
vi.mock("./liveSurface", () => ({ platformLiveSurface: () => surface }));

const { recomputeLive, setLiveHidden, startLiveTransfers, stopLiveTransfers } = await import("./liveController");

const content = (over: Partial<OfflineLiveContent> = {}): OfflineLiveContent => ({
  phase: "transferring", remaining: 1, total: 1, percent: 40, endsAtMs: Date.now() + 600_000, barStartMs: 0, single: "item1", seriesName: null, ...over,
});
/** Le moteur dessine la première fois, puis n'a rien de neuf ; forcé, il redessine. */
function engineShows(first: OfflineLiveContent): void {
  let drawn = false;
  env.step = ({ shown, force }) => {
    if (!shown) {
      const had = drawn;
      drawn = false;
      return had ? { kind: "end" } : { kind: "none", content: null };
    }
    if (drawn && !force) return { kind: "none", content: first };
    drawn = true;
    return { kind: "draw", content: first };
  };
}
const settle = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));
function move(status: string): void {
  env.appState = status;
  for (const listener of env.appListeners) listener(status);
}

beforeEach(async () => {
  stopLiveTransfers();
  setLiveHidden(false);
  await settle();
  Object.assign(env, { asked: [], live: true, changed: [], appState: "active", appListeners: [], outcome: "shown" });
  env.step = () => ({ kind: "none", content: null });
  for (const mock of [surface.show, surface.end, surface.holdTime, surface.releaseTime]) mock.mockClear();
});

describe("le suivi en direct obéit au moteur", () => {
  it("il dessine ce que le moteur dit, avec les mots de l'app, et s'efface à la fin du lot", async () => {
    engineShows(content());
    startLiveTransfers("compte");
    await settle();
    expect(surface.show).toHaveBeenCalledTimes(1);
    expect(surface.show.mock.calls[0]![1]).toMatchObject({ headline: "Titre 1" });
    env.step = () => ({ kind: "end" });
    for (const listener of env.changed) listener();
    await settle();
    expect(surface.end).toHaveBeenCalledTimes(1);
  });

  it("rien à suivre au démarrage : l'activité orpheline d'avant est effacée", async () => {
    startLiveTransfers("compte");
    await settle();
    expect(surface.show).not.toHaveBeenCalled();
    expect(surface.end).toHaveBeenCalledTimes(1);
  });

  it("un profil ouvert ou le réglage coupé : rien ne se montre, le lot continue d'être compté", async () => {
    engineShows(content());
    startLiveTransfers("compte");
    await settle();
    setLiveHidden(true);
    await settle();
    expect(surface.end).toHaveBeenCalledTimes(1);
    expect(env.asked.at(-1)).toMatchObject({ shown: false });
    setLiveHidden(false);
    await settle();
    expect(surface.show).toHaveBeenCalledTimes(2);
    env.live = false;
    await recomputeLive();
    expect(surface.end).toHaveBeenCalledTimes(2);
  });

  it("des évènements en rafale : un seul pas de plus, pas un par évènement", async () => {
    engineShows(content());
    startLiveTransfers("compte");
    for (let n = 0; n < 5; n += 1) for (const listener of env.changed) listener();
    await settle();
    expect(env.asked).toHaveLength(2);
  });
});

describe("ce que le système en fait", () => {
  it("refusée derrière : reposée au retour devant", async () => {
    env.appState = "background";
    env.outcome = "refused";
    engineShows(content());
    startLiveTransfers("compte");
    await settle();
    env.outcome = "shown";
    move("active");
    await settle();
    expect(surface.show).toHaveBeenCalledTimes(2);
  });

  it("passage derrière : l'état du moment est republié avant la suspension", async () => {
    engineShows(content());
    startLiveTransfers("compte");
    await settle();
    move("background");
    await settle();
    expect(env.asked.at(-1)).toMatchObject({ force: true });
    expect(surface.show).toHaveBeenCalledTimes(2);
  });

  it("balayée de l'écran verrouillé : jamais reposée pour ce lot", async () => {
    env.outcome = "dismissed";
    engineShows(content());
    startLiveTransfers("compte");
    await settle();
    move("background");
    move("active");
    await recomputeLive();
    expect(surface.show).toHaveBeenCalledTimes(1);
  });

  it("derrière avant la première mesure : quelques secondes de plus, rendues une fois le temps restant publié", async () => {
    vi.useFakeTimers();
    try {
      engineShows(content({ phase: "estimating", endsAtMs: null }));
      startLiveTransfers("compte");
      await vi.advanceTimersByTimeAsync(0);
      move("background");
      expect(surface.holdTime).toHaveBeenCalledTimes(1);
      env.step = () => ({ kind: "draw", content: content() });
      await recomputeLive();
      expect(surface.releaseTime).not.toHaveBeenCalled();
      await vi.advanceTimersByTimeAsync(2_000);
      expect(surface.releaseTime).toHaveBeenCalledTimes(1);
    } finally {
      vi.useRealTimers();
    }
  });

  it("derrière avec un temps restant déjà publié : rien à retenir", async () => {
    engineShows(content());
    startLiveTransfers("compte");
    await settle();
    move("background");
    expect(surface.holdTime).not.toHaveBeenCalled();
  });
});
