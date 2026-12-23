/**
 * Parité de la LISIBILITÉ d'un titre avec le cœur Rust
 * (`core/crates/tentacle-core/src/octave/playability/`) — cas communs
 * `core/parity/octave/playability.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MusicPlayableReason, MusicTrack } from "../music";
import { announcePlayability, resetLearnedPlayability, setKeptPlayabilityLookup, withLearnedPlayability, type PlayabilityPatch } from "./playabilityPatch";
import { trackPlayability, unplayableNotice, withPlayability, type UnplayableActionsInput } from "./trackPlayability";
import { isTrackUnavailable } from "./unavailableTrack";

interface Input {
  track: Record<string, unknown>;
  learned: [string, PlayabilityPatch][];
  kept: string[];
  patch: PlayabilityPatch | null;
  actions: UnplayableActionsInput;
}

const KEY = "ext:demo:1";
const TRACKS: [string, Record<string, unknown>][] = [
  ["bibliothèque", { key: "jf:1", jellyfinId: "1" }],
  ["bibliothèque marquée illisible (la bibliothèque se lit toujours)", { key: "jf:1", jellyfinId: "1", playable: "no", unavailable: "notPublic", playableReason: "region" }],
  ["extension sans marque", { key: KEY, jellyfinId: null }],
  ["extension d'avant, marquée", { key: KEY, jellyfinId: null, unavailable: "notPublic" }],
  ["extension d'avant, marque inconnue", { key: KEY, jellyfinId: null, unavailable: "futureMark" }],
  ["marque nulle", { key: KEY, jellyfinId: null, unavailable: null }],
  ["playable yes malgré une vieille marque", { key: KEY, playable: "yes", unavailable: "notStreamable" }],
  ["playable unknown malgré une marque", { key: KEY, playable: "unknown", unavailable: "notStreamable" }],
  ["playable no, mot du sondage", { key: KEY, playable: "no", playableReason: "premium", unavailable: "notStreamable" }],
  ["playable no, sans mot : la marque", { key: KEY, playable: "no", playableReason: null, unavailable: "notPublic" }],
  ["playable no, rien d'autre", { key: KEY, playable: "no" }],
  ["playable no, mot inconnu", { key: KEY, playable: "no", playableReason: "futureWord" }],
  ["playable inconnu de ce client, marque posée", { key: KEY, playable: "maybe", unavailable: "notStreamable" }],
  ["playable inconnu de ce client, sans marque", { key: KEY, playable: "maybe" }],
  ["identifiant Jellyfin vide : pas de la bibliothèque", { key: KEY, jellyfinId: "", unavailable: "notPublic" }],
  ["sans clé", { jellyfinId: null, unavailable: "notStreamable" }],
];
const PATCHES: (PlayabilityPatch | null)[] = [null, { playable: "yes" }, { playable: "no" }, { playable: "no", reason: "age" }, { playable: "unknown" }, { playable: "no", reason: null }];
const ENVS: Pick<Input, "learned" | "kept">[] = [
  { learned: [], kept: [] },
  { learned: [[KEY, { playable: "no", reason: "region" }]], kept: [] },
  { learned: [[KEY, { playable: "yes" }]], kept: [] },
  { learned: [[KEY, { playable: "no" }], ["jf:1", { playable: "no" }]], kept: [KEY] },
  { learned: [[KEY, { playable: "yes" }], [KEY, { playable: "unknown" }], ["ext:demo:2", { playable: "no" }]], kept: ["jf:1"] },
];
const ACTIONS: UnplayableActionsInput[] = [
  { canLike: true, canAddToPlaylist: true, liked: false },
  { canLike: true, canAddToPlaylist: false, liked: true },
  { canLike: false, canAddToPlaylist: false, liked: true },
  { canLike: false, canAddToPlaylist: true, liked: false },
];

const INPUTS: ParityInput<Input>[] = TRACKS.flatMap(([name, track], t) =>
  ENVS.map((env, e) => {
    const patch = PATCHES[(t + e) % PATCHES.length] ?? null;
    return { name: `${name} — appris n° ${e}, patch ${patch ? `${patch.playable}/${patch.reason ?? "-"}` : "aucun"}`, input: { track, ...env, patch, actions: ACTIONS[(t + e) % ACTIONS.length] as UnplayableActionsInput } };
  }));

describe("lisibilité d'un titre d'Octave — parité", () => {
  parityCases("octave/playability.cases.json", INPUTS, (input) => {
    const track = input.track as unknown as MusicTrack;
    resetLearnedPlayability();
    announcePlayability(new Map(input.learned));
    setKeptPlayabilityLookup((key) => input.kept.includes(key));
    const patched = input.patch ? withPlayability(track, { playable: input.patch.playable, reason: input.patch.reason as MusicPlayableReason | null | undefined }) : track;
    const learned = withLearnedPlayability(track);
    return {
      playability: trackPlayability(track),
      unavailable: isTrackUnavailable(track),
      notice: unplayableNotice(track, input.actions),
      patched: patched === track ? null : patched,
      learned: learned === track ? null : learned,
    };
  });
});
