import { describe, expect, it } from "vitest";
import { libraryTrack } from "./fixtures";
import { revivePlayback, savePlayback } from "./octaveResume";
import { INITIAL_SNAPSHOT } from "./playerState";
import { advance, createQueue, queueSections, setShuffle, type QueueState } from "./queueModel";
import { appendSuggestions, dropSuggestions, markSuggested } from "./queueSuggestions";
import {
  adoptPageSuggestions,
  continueLots,
  pageNeedsOwnSuggestions,
  pageSuggestionAsk,
  playlistRubric,
  queuedSuggestion,
  splitContextSuggestions,
  startAtSuggestion,
} from "./playlistSuggestions";

/** Octave (S1205) — la rubrique « Suggestions pour la suite » d'une playlist, et ses titres dans la file. */

const tracks = (ids: string[]) => ids.map((id) => libraryTrack(id));
const keys = (items: readonly { track: { key: string } }[]) => items.map((item) => item.track.key);
const CTX = "playlist:p1";
const playlist = tracks(["a", "b", "c"]);
const page = tracks(["s1", "s2", "s3", "s4", "s5"]);
const fresh = () => createQueue(playlist, 0, { contextId: CTX });
const to = (q: QueueState, key: string): QueueState => ({ ...q, cursor: q.items.findIndex((item) => item.track.key === `jf:${key}`) });

describe("la première demande de la page", () => {
  it("le ton vient de la playlist (ses derniers titres en dernier), aucun de ses titres n'est proposé, 5 titres", () => {
    const ask = pageSuggestionAsk("p1", tracks(["a", "b", "a", "c"]));
    expect(ask).toEqual({ seeds: ["jf:b", "jf:a", "jf:c"], exclude: ["jf:b", "jf:a", "jf:c"], count: 5, playlistId: "p1" });
  });

  it("au-delà des bornes du contrat, les derniers titres de la playlist", () => {
    const ask = pageSuggestionAsk("p1", tracks(Array.from({ length: 70 }, (_, i) => `t${i}`)));
    expect(ask.seeds).toHaveLength(50);
    expect(ask.seeds.at(-1)).toBe("jf:t69");
  });

  it("la page demande les siennes tant que la file ne vient pas d'elle, ou n'en porte aucune", () => {
    expect(pageNeedsOwnSuggestions(createQueue(playlist, 0, { contextId: "album:x" }), CTX)).toBe(true);
    expect(pageNeedsOwnSuggestions(fresh(), CTX)).toBe(true);
    expect(pageNeedsOwnSuggestions(adoptPageSuggestions(fresh(), CTX, page, true), CTX)).toBe(false);
  });
});

describe("ce que montre la rubrique", () => {
  it("en attente, puis les suggestions de la page (5 au plus) ; rien si la page n'en a pas", () => {
    expect(playlistRubric({ queue: fresh(), contextId: CTX, enabled: true, pageTracks: undefined })).toEqual({ kind: "loading" });
    const shown = playlistRubric({ queue: fresh(), contextId: CTX, enabled: true, pageTracks: [...page, libraryTrack("s6")] });
    expect(shown?.kind === "page" && keys(shown.tracks.map((track) => ({ track })))).toEqual(["jf:s1", "jf:s2", "jf:s3", "jf:s4", "jf:s5"]);
    expect(playlistRubric({ queue: fresh(), contextId: CTX, enabled: true, pageTracks: [] })).toBeNull();
    expect(playlistRubric({ queue: fresh(), contextId: CTX, enabled: true, pageTracks: null })).toBeNull();
  });

  it("réglage coupé, capacité absente ou hors ligne (la porte fermée) : pas de rubrique", () => {
    expect(playlistRubric({ queue: fresh(), contextId: CTX, enabled: false, pageTracks: page })).toBeNull();
  });

  it("répétition allumée (tout ou un titre) : pas de rubrique, et rien n'entre dans la file", () => {
    for (const repeat of ["all", "one"] as const) {
      const q = { ...fresh(), repeat };
      expect(playlistRubric({ queue: q, contextId: CTX, enabled: true, pageTracks: page })).toBeNull();
      expect(adoptPageSuggestions(q, CTX, page, true)).toBe(q);
    }
  });

  it("une seule vérité : la file de cette playlist porte des suggestions → la rubrique montre celles de la file", () => {
    const q = adoptPageSuggestions(fresh(), CTX, tracks(["q1", "q2"]), true);
    const shown = playlistRubric({ queue: q, contextId: CTX, enabled: true, pageTracks: page });
    expect(shown?.kind).toBe("queue");
    expect(shown?.kind === "queue" && keys(shown.items)).toEqual(["jf:q1", "jf:q2"]);
    expect(shown?.kind === "queue" && shown.currentUid).toBeNull();
  });

  it("une file d'un autre contexte ne change rien à la page", () => {
    const other = appendSuggestions(createQueue(playlist, 0, { contextId: "album:x" }), tracks(["z"]), new Set());
    expect(playlistRubric({ queue: other, contextId: CTX, enabled: true, pageTracks: page })?.kind).toBe("page");
  });
});

describe("de la playlist aux suggestions, 5 puis 5", () => {
  it("lancée depuis la page : les 5 de la rubrique au bout de la file, marquées, dans l'ordre affiché, lot 1", () => {
    const q = adoptPageSuggestions(fresh(), CTX, page, true);
    expect(keys(q.items)).toEqual(["jf:a", "jf:b", "jf:c", "jf:s1", "jf:s2", "jf:s3", "jf:s4", "jf:s5"]);
    expect(q.items.slice(3).every((item) => item.suggested === "continue" && item.batch === 1)).toBe(true);
    // Après le dernier titre de la playlist, la lecture passe au premier de la rubrique.
    const moved = advance(to(q, "c"), true);
    expect(moved?.items[moved.cursor]?.track.key).toBe("jf:s1");
  });

  it("le titre qui joue est marqué dans la rubrique ; le lot suivant arrive, la rubrique garde le lot en cours", () => {
    let q = adoptPageSuggestions(fresh(), CTX, page, true);
    q = to(q, "s4");
    q = appendSuggestions(q, tracks(["n1", "n2", "n3", "n4", "n5"]), new Set());
    expect(continueLots(q).map((lot) => lot.length)).toEqual([5, 5]);
    const during = playlistRubric({ queue: q, contextId: CTX, enabled: true, pageTracks: undefined });
    expect(during?.kind === "queue" && keys(during.items)).toEqual(["jf:s1", "jf:s2", "jf:s3", "jf:s4", "jf:s5"]);
    expect(during?.kind === "queue" && during.currentUid).toBe(q.items[q.cursor]?.uid);
    // La lecture entre dans le nouveau lot : la rubrique montre CE lot (pas une liste qui s'allonge) ; la file garde tout.
    const next = to(q, "n1");
    const after = playlistRubric({ queue: next, contextId: CTX, enabled: true, pageTracks: undefined });
    expect(after?.kind === "queue" && keys(after.items)).toEqual(["jf:n1", "jf:n2", "jf:n3", "jf:n4", "jf:n5"]);
    expect(next.items).toHaveLength(13);
  });

  it("la file ne les reprend pas deux fois : déjà des suggestions → rien n'est adopté", () => {
    const q = adoptPageSuggestions(fresh(), CTX, page, true);
    expect(adoptPageSuggestions(q, CTX, tracks(["x"]), true)).toBe(q);
  });

  it("répétition allumée après coup : les titres de la lecture continue quittent la file, la rubrique aussi", () => {
    const q = { ...adoptPageSuggestions(fresh(), CTX, page, true), repeat: "all" as const };
    const dropped = dropSuggestions(q);
    expect(keys(dropped.items)).toEqual(["jf:a", "jf:b", "jf:c"]);
    expect(playlistRubric({ queue: dropped, contextId: CTX, enabled: true, pageTracks: page })).toBeNull();
  });
});

describe("toucher un titre de la rubrique", () => {
  it("file d'ailleurs : la playlist lancée, les suggestions au bout, la lecture saute au titre touché, la suite suit", () => {
    const q = startAtSuggestion(fresh(), CTX, page, "jf:s3", true);
    expect(q.items[q.cursor]?.track.key).toBe("jf:s3");
    expect(keys(q.items.slice(q.cursor + 1))).toEqual(["jf:s4", "jf:s5"]);
  });

  it("file de la playlist qui le porte déjà : on retrouve son entrée", () => {
    const q = adoptPageSuggestions(fresh(), CTX, page, true);
    expect(queuedSuggestion(q, CTX, "jf:s2")?.track.key).toBe("jf:s2");
    expect(queuedSuggestion(q, "playlist:autre", "jf:s2")).toBeNull();
  });
});

describe("aléatoire, Enrichir, file, reprise", () => {
  it("l'aléatoire ne mêle jamais les suggestions : elles restent après la playlist, dans leur ordre", () => {
    const many = createQueue(tracks(["a", "b", "c", "d", "e", "f"]), 0, { contextId: CTX });
    const q = adoptPageSuggestions(many, CTX, page, true);
    let seed = 0.37;
    const random = () => (seed = (seed * 9301 + 49297) % 233280 / 233280);
    const shuffled = setShuffle(q, true, random);
    expect(keys(shuffled.items.slice(-5))).toEqual(["jf:s1", "jf:s2", "jf:s3", "jf:s4", "jf:s5"]);
    expect(keys(setShuffle(shuffled, false).items)).toEqual(keys(q.items));
  });

  it("Enrichir intact : ses titres restent intercalés et marqués `enrich`, hors de la rubrique", () => {
    const enriched = markSuggested(createQueue(tracks(["a", "e1", "b"]), 0, { contextId: CTX }), new Set(["jf:e1"]));
    const q = adoptPageSuggestions(enriched, CTX, page, true);
    expect(q.items[1]?.suggested).toBe("enrich");
    expect(keys(continueLots(q)[0] ?? [])).toEqual(["jf:s1", "jf:s2", "jf:s3", "jf:s4", "jf:s5"]);
    const split = splitContextSuggestions(queueSections(q).contextQueue);
    expect(keys(split.context)).toEqual(["jf:e1", "jf:b"]);
    expect(keys(split.suggestions)).toHaveLength(5);
  });

  it("la reprise de session garde les lots", () => {
    let q = adoptPageSuggestions(fresh(), CTX, page, true);
    q = appendSuggestions(to(q, "s4"), tracks(["n1"]), new Set());
    const saved = savePlayback({ ...INITIAL_SNAPSHOT, queue: q, current: q.items[q.cursor]!.track }, 0);
    const revived = revivePlayback(JSON.parse(JSON.stringify(saved)));
    expect(continueLots(revived!.queue).map((lot) => lot.length)).toEqual([5, 1]);
  });

  it("une sauvegarde d'avant les lots range ses suggestions dans le premier", () => {
    const q = adoptPageSuggestions(fresh(), CTX, page, true);
    const saved = savePlayback({ ...INITIAL_SNAPSHOT, queue: q, current: q.items[0]!.track }, 0)!;
    const { batches: _drop, ...old } = saved;
    expect(continueLots(revivePlayback(old)!.queue).map((lot) => lot.length)).toEqual([5]);
  });
});
