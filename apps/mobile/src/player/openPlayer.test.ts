import { beforeEach, describe, expect, it, vi } from "vitest";

const { push, replace, ask, door } = vi.hoisted(() => ({
  push: vi.fn(), replace: vi.fn(), ask: vi.fn(() => Promise.resolve({ ok: true, data: null })), door: { current: {} as object | null },
}));
vi.mock("expo-router", () => ({ router: { push, replace } }));
vi.mock("@tentacle-tv/api-client", () => ({ askCore: ask, readyCoreDoor: () => door.current }));
vi.mock("./session/playerSetup", () => ({ playerSetup: () => ({ locale: "fr" }) }));

const { aimPlayer, openPlayer, registerOpenPlayer, releaseOpenPlayer } = await import("./openPlayer");

describe("lancer un titre", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    door.current = {};
    releaseOpenPlayer();
  });

  it("vise la séance du moteur, puis ouvre la page", () => {
    openPlayer({ itemId: "film", version: "v1" });
    expect(ask).toHaveBeenCalledWith(door.current, {
      domain: "playback", type: "aimSession", target: { itemId: "film", version: "v1", startSeconds: null, fromServer: false }, setup: { locale: "fr" },
    });
    expect(push).toHaveBeenCalledWith("/watch/film?version=v1");
  });

  it("depuis un lecteur, remplace au lieu d'empiler", () => {
    registerOpenPlayer(() => undefined);
    openPlayer("suivant");
    expect(push).not.toHaveBeenCalled();
    expect(replace).toHaveBeenCalledWith("/watch/suivant");
  });

  it("sans moteur, ouvre quand même", () => {
    door.current = null;
    aimPlayer("film");
    openPlayer("film");
    expect(ask).not.toHaveBeenCalled();
    expect(push).toHaveBeenCalledOnce();
  });

  it("le lecteur remplacé ne désinscrit pas son remplaçant", () => {
    const first = vi.fn();
    const second = vi.fn();
    const leave = registerOpenPlayer(first);
    registerOpenPlayer(second);
    leave();
    expect(releaseOpenPlayer()).toBe(true);
    expect(second).toHaveBeenCalledOnce();
    expect(first).not.toHaveBeenCalled();
    expect(releaseOpenPlayer()).toBe(false);
  });
});
