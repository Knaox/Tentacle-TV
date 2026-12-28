import { describe, expect, it } from "vitest";
import type { SavedPlayback } from "@tentacle-tv/core/generated/octave/SavedPlayback";
import { WIDGET_KEY, atTrack, claimWidget, keepListening, listeningOwner, readListening, recentFirst, type TextStorage } from "./lastListening";
import { keepWidgetAsk, takeWidgetAsk, widgetAskOf } from "./widgetLink";

const memory = (): TextStorage & { values: Map<string, string> } => {
  const values = new Map<string, string>();
  return { values, getItem: (key) => values.get(key) ?? null, setItem: (key, value) => void values.set(key, value), removeItem: (key) => void values.delete(key) };
};
const playback = (contextId: string | null): SavedPlayback => ({
  v: 1, tracks: [{ key: "a" }, { key: "b" }, { key: "c" }], cursor: 0, original: [0, 1, 2], shuffle: false, repeat: "off", contextId, positionMs: 42_000,
});

describe("la dernière écoute, pour le widget", () => {
  it("se retrouve pour le même compte, jamais pour un autre", () => {
    const storage = memory();
    keepListening(storage, "nora", playback("playlist:p1"));
    expect(readListening(storage, "nora")?.playback?.positionMs).toBe(42_000);
    expect(readListening(storage, "malo")).toBeNull();
    expect(listeningOwner(storage)).toBe("nora");
  });

  it("retient les dernières playlists, la plus récente d'abord ; un album n'en est pas une", () => {
    const storage = memory();
    for (const context of ["playlist:p1", "playlist:p2", "album:x", "playlist:p1"]) keepListening(storage, "nora", playback(context));
    expect(readListening(storage, "nora")?.recent).toEqual(["p1", "p2"]);
    expect(recentFirst(["p0", "p1", "p2", "p3"], ["p2", "p1"], (id) => id)).toEqual(["p2", "p1", "p0", "p3"]);
  });

  it("des playlists données suffisent à dire à qui est le widget ; l'écoute gardée n'y perd rien", () => {
    const storage = memory();
    claimWidget(storage, "nora");
    expect(listeningOwner(storage)).toBe("nora");
    keepListening(storage, "nora", playback("playlist:p1"));
    claimWidget(storage, "nora");
    expect(readListening(storage, "nora")?.recent).toEqual(["p1"]);
  });

  it("un stockage illisible n'est rien", () => {
    const storage = memory();
    storage.setItem(WIDGET_KEY, "{");
    expect(readListening(storage, "nora")).toBeNull();
    expect(listeningOwner(storage)).toBeNull();
  });

  it("reprend au titre que le widget montre, depuis son début ; sinon là où l'on en était", () => {
    expect(atTrack(playback(null), "b")).toMatchObject({ cursor: 1, positionMs: 0 });
    expect(atTrack(playback(null), "a")).toMatchObject({ cursor: 0, positionMs: 42_000 });
    expect(atTrack(playback(null), "z")).toMatchObject({ cursor: 0, positionMs: 42_000 });
    expect(atTrack(playback(null), null)).toMatchObject({ cursor: 0 });
  });
});

describe("le lien d'un widget", () => {
  it("se lit, se garde, et se prend une fois", () => {
    expect(widgetAskOf("tentacle://octave")).toBeNull();
    expect(widgetAskOf("tentacle://octave/playlist/42")).toBeNull();
    expect(keepWidgetAsk("tentacle://octave-play?playlist=p%2F1")).toBe(true);
    expect(takeWidgetAsk()).toEqual({ kind: "playlist", id: "p/1" });
    expect(takeWidgetAsk()).toBeNull();
  });
});
