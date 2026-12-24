/**
 * Parité de « Titres likés + en attente » avec le cœur Rust (`core/crates/tentacle-core/src/octave/lists/pending_liked.rs`)
 * — cas communs `core/parity/octave/merge-liked.cases.json` : des favoris de la bibliothèque et des attentes de
 * l'extension (j'aime, ajouts de playlist, échecs, notes, entrées importées, jumeaux par clé, par MBID, par titre et
 * artiste, dates égales), rejoués par la porte (`octave.page` › `mergeLiked`).
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MusicTrack, PendingMusicItem } from "../music";
import { externalTrack, libraryTrack } from "./fixtures";
import { seededRandom } from "./octaveParityKit.parity.test";
import { mergeLiked } from "./pendingMerge";

type Input = { liked: MusicTrack[]; pending: PendingMusicItem[] };
const TITLES = ["Aube", "Brume", "Crête", "Dune"];
const MBID = (n: number) => `${String(n).padStart(8, "0")}-0000-4000-8000-000000000000`;

function cases(): ParityInput<Input>[] {
  const out: ParityInput<Input>[] = [];
  for (let seed = 1; seed <= 40; seed += 1) {
    const rand = seededRandom(seed * 6_007);
    const liked = Array.from({ length: Math.floor(rand() * 5) }, (_, i) =>
      libraryTrack(`l${i}`, { title: TITLES[Math.floor(rand() * TITLES.length)]!, mbids: { recording: rand() < 0.3 ? MBID(Math.floor(rand() * 4)) : null, release: null, releaseGroup: null, artists: [] } }));
    const pending: PendingMusicItem[] = Array.from({ length: Math.floor(rand() * 6) }, (_, i) => {
      const key = rand() < 0.15 && liked[0] ? liked[0].key.replace("jf:", "") : `p${i % 4}`;
      const track = externalTrack("demo", key, { title: TITLES[Math.floor(rand() * TITLES.length)]!, mbids: { recording: rand() < 0.3 ? MBID(Math.floor(rand() * 4)) : null, release: null, releaseGroup: null, artists: [] } });
      return {
        operationId: `op${i}`, externalId: key, kind: rand() < 0.8 ? "like" : "playlistAdd", playlistId: null, position: null, track,
        state: rand() < 0.2 ? "failed" : "pending", createdAt: Math.floor(rand() * 3),
        ...(rand() < 0.2 ? { note: rand() < 0.5 ? "Ne peut pas entrer" : "" } : {}),
        ...(rand() < 0.15 ? { imported: true as const } : {}),
      } as PendingMusicItem;
    });
    out.push({ name: `likés n° ${seed}`, input: { liked, pending } });
  }
  return out;
}

describe("parité — « Titres likés » et ses attentes", () => {
  parityCases("octave/merge-liked.cases.json", cases(), ({ liked, pending }) => mergeLiked(liked, pending));
});
