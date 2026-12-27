import { describe, expect, it } from "vitest";
import type { OctaveQueueRow } from "@tentacle-tv/core/generated/octave/OctaveQueueRow";
import { dropOf, queueLines } from "./queueRows";

const entry = (uid: string): OctaveQueueRow => ({ uid, key: `k:${uid}`, title: uid, artist: "", artworkUrl: null, artwork: null, durationMs: null, unavailable: false });
const file = { user: [entry("u1"), entry("u2")], context: [entry("c1"), entry("c2"), entry("c3")], suggested: [entry("s1"), entry("s2")] };

describe("la file à plat", () => {
  it("chaque part a son titre, dans l'ordre où elle sera lue", () => {
    expect(queueLines(file).lines.map((line) => line.key)).toEqual(["head:user", "u1", "u2", "head:context", "c1", "c2", "c3", "head:suggested", "s1", "s2"]);
  });

  it("une part vide n'a pas de titre ; rien du tout, aucune ligne", () => {
    expect(queueLines({ ...file, user: [], suggested: [] }).lines.map((line) => line.key)).toEqual(["head:context", "c1", "c2", "c3"]);
    expect(queueLines(null).lines).toEqual([]);
  });
});

describe("ranger la file", () => {
  it("une entrée reste dans sa part, un titre de part ne bouge pas", () => {
    const { bounds } = queueLines(file);
    expect(bounds(1)).toEqual({ min: 1, max: 2 });
    expect(bounds(5)).toEqual({ min: 4, max: 6 });
    expect(bounds(3)).toEqual({ min: 3, max: 3 });
  });

  const lines = queueLines(file);
  const drop = (from: number, to: number, now = file) => dropOf(lines, queueLines(now), from, to);

  it("un lâcher dit l'entrée et sa place dans sa part", () => {
    expect(drop(6, 4)).toEqual({ uid: "c3", toIndex: 0 });
    expect(drop(4, 6)).toEqual({ uid: "c1", toIndex: 2 });
    expect(drop(2, 1)).toEqual({ uid: "u2", toIndex: 0 });
  });

  it("une suggestion se compte parmi les suggestions, comme le moteur", () => {
    expect(drop(9, 8)).toEqual({ uid: "s2", toIndex: 0 });
  });

  it("hors de sa part, ou sur un titre de part : rien", () => {
    expect(drop(1, 5)).toBeNull();
    expect(drop(0, 1)).toBeNull();
  });

  it("le titre suivant s'est lancé pendant le geste : l'entrée va entre les mêmes voisines", () => {
    // Sans ses clés, « c3 à la place 1 » l'aurait mise après c2, déjà passée devant.
    const later = { ...file, context: file.context.slice(1) };
    expect(drop(6, 5, later)).toEqual({ uid: "c3", toIndex: 0 });
    // La voisine visée est partie : la suivante répond.
    expect(drop(6, 4, later)).toEqual({ uid: "c3", toIndex: 0 });
  });

  it("lâchée au bout, elle reste derrière la dernière qu'on voyait", () => {
    const longer = { ...file, context: [...file.context, entry("c4")] };
    expect(drop(4, 6, longer)).toEqual({ uid: "c1", toIndex: 2 });
  });

  it("l'entrée tenue joue déjà : rien à ranger", () => {
    expect(drop(4, 5, { ...file, context: file.context.slice(1) })).toBeNull();
  });
});
