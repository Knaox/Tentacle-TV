import { beforeEach, describe, expect, it, vi } from "vitest";
import type { TFunction } from "i18next";
import type { MusicTrack } from "@tentacle-tv/shared/music";

const world = vi.hoisted(() => ({ asked: [] as Record<string, unknown>[], answers: [] as unknown[], notices: [] as string[], choice: "skip" as string, questions: [] as unknown[] }));
vi.mock("react-i18next", () => ({ useTranslation: () => ({ t: (key: string) => key }) }));
vi.mock("@tentacle-tv/api-client", () => ({ onCoreDoorReady: () => undefined, useCoreQuery: () => ({ data: undefined }) }));
vi.mock("../pages/env/notices", () => ({ showNotice: (kind: string, message: string, options?: { title?: string }) => world.notices.push([kind, options?.title, message].filter(Boolean).join(" ")) }));
vi.mock("./octaveAsk", () => ({
  octaveAsk: async (ask: Record<string, unknown>) => {
    world.asked.push(ask);
    return world.answers.shift() ?? null;
  },
}));
vi.mock("./duplicateAsk", () => ({
  askDuplicates: async (question: unknown) => {
    world.questions.push(question);
    return world.choice;
  },
}));

const { gesturesOf } = await import("./useTrackGestures");
const { heartOf } = await import("./hearts");

const t = ((key: string, options?: Record<string, unknown>) => (options ? `${key}(${Object.values(options).join(",")})` : key)) as unknown as TFunction;
const track = (key: string, over: Partial<MusicTrack> = {}) => ({ key, title: key, favorite: false, availability: "library", jellyfinId: key, external: null, ...over }) as unknown as MusicTrack;
const outside = (key: string, favorite = false) => track(key, { availability: "remote", jellyfinId: null, favorite, external: { pluginId: "demo", id: key } });
const ALL = { pluginId: "demo", like: true, unlike: true, addToPlaylist: true };
const NOTHING_ASKED = { asks: false, duplicates: 0, total: 1, added: 1, waiting: 0, left: null, refusal: null };
const party = { jellyfinId: "p", name: "Soirée" };
const settle = () => new Promise((done) => setTimeout(done, 0));

beforeEach(() => {
  Object.assign(world, { asked: [], answers: [], notices: [], questions: [], choice: "skip" });
});

describe("les gestes sur un titre", () => {
  it("un titre d'ailleurs suit le droit du compte ; un cœur se retire toujours", () => {
    const none = gesturesOf({ ...ALL, like: false, addToPlaylist: false }, t);
    expect([none.canLike(track("a")), none.canAddToPlaylist(track("a"))]).toEqual([true, true]);
    expect([none.canLike(outside("x")), none.canAddToPlaylist(outside("x"))]).toEqual([false, false]);
    expect(none.canLike(outside("y", true))).toBe(true);
    expect(gesturesOf({ ...ALL, pluginId: "autre" }, t).canLike(outside("x"))).toBe(false);
  });

  it("le cœur se pose au doigt ; refusé, il revient, et la limite du jour dit son nombre", async () => {
    world.answers = [{ done: false, pending: false, left: null, refusal: { reason: "quota", dailyLimit: 5 } }];
    gesturesOf(ALL, t).toggleLike(outside("z"));
    expect(heartOf("z")).toBe(true);
    await settle();
    expect(heartOf("z")).toBe(false);
    expect(world.notices).toEqual(["error rights.quotaTitle rights.quotaReached(5)"]);
  });

  it("deux touchers de suite partent dans l'ordre", async () => {
    const done = { done: true, pending: false, left: null, refusal: null };
    world.answers = [done, done];
    const gestures = gesturesOf(ALL, t);
    gestures.toggleLike(track("d"));
    gestures.toggleLike(track("d"));
    await settle();
    expect(world.asked.map((ask) => ask.liked)).toEqual([true, false]);
    expect(heartOf("d")).toBe(false);
  });

  it("déjà là : la question d'abord, puis le choix repart ; y renoncer n'envoie rien", async () => {
    const asks = { ...NOTHING_ASKED, asks: true, added: 0, duplicates: 1, total: 2 };
    world.answers = [asks, { ...NOTHING_ASKED, added: 1, total: 2 }];
    expect(await gesturesOf(ALL, t).addToPlaylist([track("a"), track("b")], party)).toBe(true);
    expect(world.questions).toEqual([{ title: null, duplicates: 1, total: 2, playlist: "Soirée" }]);
    expect(world.asked.map((ask) => ask.duplicates)).toEqual([undefined, "skip"]);
    expect(world.notices).toEqual(["success selection.added(1,Soirée)"]);

    Object.assign(world, { asked: [], answers: [asks], choice: "cancel" });
    expect(await gesturesOf(ALL, t).addToPlaylist([track("a")], party)).toBe(false);
    expect(world.asked).toHaveLength(1);
  });

  it("un ajout qui attend la bibliothèque le dit, et ce qu'il reste quand on approche de la limite", async () => {
    world.answers = [{ ...NOTHING_ASKED, waiting: 1, left: 2 }];
    await gesturesOf(ALL, t).addToPlaylist([outside("x")], party);
    expect(world.notices).toEqual(["success playlist.addedPending(Soirée) rights.remaining(2)"]);
  });
});
