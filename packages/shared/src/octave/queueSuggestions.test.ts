import { describe, expect, it } from "vitest";
import { libraryTrack } from "./fixtures";
import { revivePlayback, savePlayback } from "./octaveResume";
import { INITIAL_SNAPSHOT } from "./playerState";
import { advance, createQueue, cycleRepeat, setShuffle, type QueueState } from "./queueModel";
import { appendSuggestions, markSuggested, CONTINUOUS_BATCH, continuousDue, dropSuggestions, SUGGESTION_SEEDS_LIMIT, suggestionAsk, upcomingSuggestions } from "./queueSuggestions";

/** Octave (M-17) — la lecture continue : quand, quoi demander, comment les suggestions entrent dans la file. */

const tracks = (ids: string[]) => ids.map((id) => libraryTrack(id));
const keys = (q: QueueState) => q.items.map((item) => item.track.key);

describe("quand demander un paquet", () => {
  const q = createQueue(tracks(["a", "b", "c"]), 0, { contextId: "playlist:1" });

  it("à l'avant-dernier titre de la file, répétition coupée, réglage allumé", () => {
    expect(continuousDue(q, true)).toBe(false);
    expect(continuousDue({ ...q, cursor: 1 }, true)).toBe(true);
    expect(continuousDue({ ...q, cursor: 2 }, true)).toBe(true);
  });

  it("jamais avec la répétition (tout ou un titre), jamais réglage coupé, jamais sans file", () => {
    const end = { ...q, cursor: 2 };
    expect(continuousDue({ ...end, repeat: "all" }, true)).toBe(false);
    expect(continuousDue({ ...end, repeat: "one" }, true)).toBe(false);
    expect(continuousDue(end, false)).toBe(false);
    expect(continuousDue(createQueue([], 0), true)).toBe(false);
  });
});

describe("la demande", () => {
  it("graines = ce qui a joué (le plus récent EN DERNIER), exclusion = la file et la séance", () => {
    const q = { ...createQueue(tracks(["a", "b", "c", "d"]), 0, { contextId: "album:1" }), cursor: 2 };
    const ask = suggestionAsk(q, new Set(["jf:z"]));
    expect(ask.seeds).toEqual(["jf:a", "jf:b", "jf:c"]);
    expect([...ask.exclude].sort()).toEqual(["jf:a", "jf:b", "jf:c", "jf:d", "jf:z"]);
    expect(ask.count).toBe(CONTINUOUS_BATCH);
    expect(ask.playlistId).toBeUndefined();
  });

  it("une file née d'une playlist la nomme (le serveur écarte tous ses titres)", () => {
    const q = createQueue(tracks(["a"]), 0, { contextId: "playlist:p-42" });
    expect(suggestionAsk(q, []).playlistId).toBe("p-42");
  });

  it("au-delà des bornes du contrat, les plus récentes", () => {
    const many = tracks(Array.from({ length: 80 }, (_, i) => `t${i}`));
    const q = { ...createQueue(many, 0), cursor: 79 };
    const ask = suggestionAsk(q, []);
    expect(ask.seeds).toHaveLength(SUGGESTION_SEEDS_LIMIT);
    expect(ask.seeds.at(-1)).toBe("jf:t79");
    expect(ask.seeds[0]).toBe("jf:t30");
  });

  it("les suggestions déjà jouées ne servent pas de graines tant que la file a ses propres titres", () => {
    let q = createQueue(tracks(["a"]), 0);
    q = appendSuggestions(q, tracks(["s1", "s2"]), new Set());
    q = { ...q, cursor: 2 };
    expect(suggestionAsk(q, new Set()).seeds).toEqual(["jf:a"]);
  });
});

describe("l'ajout dans la file", () => {
  it("au bout, marqué, sans doublon de la file ni de la séance", () => {
    const q = createQueue(tracks(["a", "b"]), 1, { contextId: "album:1" });
    const next = appendSuggestions(q, tracks(["b", "s1", "s1", "s2", "old"]), new Set(["jf:old"]));
    expect(keys(next)).toEqual(["jf:a", "jf:b", "jf:s1", "jf:s2"]);
    expect(next.items.slice(2).every((item) => item.suggested === "continue")).toBe(true);
    expect(next.items.slice(0, 2).some((item) => item.suggested)).toBe(false);
    // Dans la suite du contexte : jamais de la file d'attente de l'utilisateur.
    expect(next.original).toHaveLength(4);
    expect(upcomingSuggestions(next)).toHaveLength(2);
  });

  it("rien de nouveau : la même file", () => {
    const q = createQueue(tracks(["a"]), 0);
    expect(appendSuggestions(q, tracks(["a"]), new Set())).toBe(q);
  });

  it("la file avance sur les suggestions, puis s'arrête à leur bout si rien ne suit", () => {
    let q = createQueue(tracks(["a"]), 0);
    expect(advance(q, true)).toBeNull();
    q = appendSuggestions(q, tracks(["s1"]), new Set());
    const moved = advance(q, true)!;
    expect(moved.items[moved.cursor]?.suggested).toBe("continue");
    expect(advance(moved, true)).toBeNull();
  });

  it("l'aléatoire éteint garde les suggestions au bout", () => {
    let q = createQueue(tracks(["a", "b", "c"]), 0, { shuffle: true, random: () => 0.3 });
    q = appendSuggestions(q, tracks(["s1"]), new Set());
    const plain = setShuffle(q, false);
    expect(keys(plain).at(-1)).toBe("jf:s1");
  });
});

describe("la répétition allumée retire les suggestions", () => {
  it("toutes, sauf celle qui joue", () => {
    let q = createQueue(tracks(["a", "b"]), 0);
    q = appendSuggestions(q, tracks(["s1", "s2", "s3"]), new Set());
    q = { ...q, cursor: 3, repeat: cycleRepeat("off") };
    const dropped = dropSuggestions(q);
    expect(keys(dropped)).toEqual(["jf:a", "jf:b", "jf:s2"]);
    expect(dropped.cursor).toBe(2);
    expect(dropped.items[dropped.cursor]?.track.key).toBe("jf:s2");
  });

  it("rien à retirer : la même file", () => {
    const q = createQueue(tracks(["a"]), 0);
    expect(dropSuggestions(q)).toBe(q);
  });

  it("les titres d'une playlist ENRICHIE restent (ils font partie de la playlist affichée)", () => {
    let q = markSuggested(createQueue(tracks(["a", "e1", "b"]), 0, { contextId: "playlist:p" }), new Set(["jf:e1"]));
    q = appendSuggestions(q, tracks(["s1"]), new Set());
    expect(keys(dropSuggestions(q))).toEqual(["jf:a", "jf:e1", "jf:b"]);
  });

  it("la reprise distingue les deux marques", () => {
    let q = markSuggested(createQueue(tracks(["a", "e1"]), 0), new Set(["jf:e1"]));
    q = appendSuggestions(q, tracks(["s1"]), new Set());
    const saved = savePlayback({ ...INITIAL_SNAPSHOT, queue: q, current: q.items[0]!.track }, 0)!;
    expect(revivePlayback(saved)!.queue.items.map((item) => item.suggested ?? false)).toEqual([false, "enrich", "continue"]);
  });
});

describe("la reprise garde la marque", () => {
  it("une session sauvée puis refaite marque les mêmes titres", () => {
    let q = createQueue(tracks(["a"]), 0);
    q = appendSuggestions(q, tracks(["s1"]), new Set());
    const saved = savePlayback({ ...INITIAL_SNAPSHOT, queue: q, current: q.items[0]!.track }, 0)!;
    expect(saved.suggested).toEqual([1]);
    const revived = revivePlayback(saved)!;
    expect(revived.queue.items.map((item) => item.suggested ?? false)).toEqual([false, "continue"]);
  });
});

describe("une playlist enrichie lancée", () => {
  it("ses titres suggérés sont marqués dans la file, les autres non", () => {
    const q = createQueue(tracks(["a", "s1", "b"]), 0, { contextId: "playlist:p" });
    const marked = markSuggested(q, new Set(["jf:s1"]));
    expect(marked.items.map((item) => item.suggested ?? false)).toEqual([false, "enrich", false]);
    expect(markSuggested(q, new Set())).toBe(q);
    expect(markSuggested(marked, new Set(["jf:s1"]))).toBe(marked);
  });
});
