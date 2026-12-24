/**
 * Parité des bulles de réactions avec le cœur Rust
 * (`core/crates/tentacle-core/src/watch_together/reaction_bursts.rs`) — cas
 * communs `core/parity/watch_together/reaction_bursts.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { reactionBursts, type ReactionLike } from "./reactionBursts";

const r = (key: string, userId: string, emoji: string, count?: number): ReactionLike =>
  ({ key, userId, username: `nom-${userId}`, emoji, ...(count === undefined ? {} : { count }) });
const gif = (key: string, userId: string, url: string, w?: number): ReactionLike =>
  ({ key, userId, username: `nom-${userId}`, gif: { url, ...(w === undefined ? {} : { w, h: 90 }) } });

const INPUTS: ParityInput<{ reactions: ReactionLike[]; max: number | null }>[] = [
  { name: "rien", input: { reactions: [], max: null } },
  { name: "une réaction", input: { reactions: [r("k1", "u1", "🔥")], max: null } },
  { name: "la même rafale nourrie trois fois", input: { reactions: [r("k1", "u1", "🔥"), r("k2", "u1", "🔥", 4), r("k3", "u1", "🔥")], max: null } },
  { name: "deux membres, le même emoji", input: { reactions: [r("k1", "u1", "🔥"), r("k2", "u2", "🔥")], max: null } },
  { name: "la rafale nourrie passe en dernier", input: { reactions: [r("a", "u1", "😂"), r("b", "u2", "❤️"), r("c", "u1", "😂", 2)], max: null } },
  { name: "plus de bulles que le plafond", input: { reactions: Array.from({ length: 12 }, (_, i) => r(`k${i}`, `u${i}`, "👍")), max: null } },
  { name: "plafond de deux", input: { reactions: [r("a", "u1", "😂"), r("b", "u2", "❤️"), r("c", "u3", "😮")], max: 2 } },
  { name: "plafond nul : tout (slice(-0))", input: { reactions: [r("a", "u1", "😂"), r("b", "u2", "❤️")], max: 0 } },
  { name: "un GIF et un emoji du même membre", input: { reactions: [gif("g1", "u1", "https://t.klipy.com/a.gif", 160), r("e1", "u1", "😭")], max: null } },
  { name: "le même GIF deux fois", input: { reactions: [gif("g1", "u1", "https://t.klipy.com/a.gif"), gif("g2", "u1", "https://t.klipy.com/a.gif", 120)], max: null } },
  { name: "une réaction sans emoji ni GIF", input: { reactions: [{ key: "x", userId: "u1", username: "A" }], max: null } },
  { name: "emoji composé et identifiant hors ASCII (voie par unités UTF-16)", input: { reactions: [r("k1", "ütïlisateur-😀", "👨‍👩‍👧‍👦"), r("k2", "u2", "🇫🇷")], max: null } },
];

describe("bulles de réactions — parité", () => {
  parityCases("watch_together/reaction_bursts.cases.json", INPUTS, ({ reactions, max }) =>
    max === null ? reactionBursts(reactions) : reactionBursts(reactions, max));
});
