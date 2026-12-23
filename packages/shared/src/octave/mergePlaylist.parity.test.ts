/**
 * Parité d'une playlist et de ses attentes avec le cœur Rust (`core/crates/tentacle-core/src/octave/lists/
 * pending_playlist.rs`) — cas communs `core/parity/octave/merge-playlist.cases.json` : des entrées Jellyfin (positions
 * dans le désordre, rangs de la source ou non) et des attentes (ajouts de CETTE playlist ou d'une autre, « j'aime »,
 * positions dites ou non, rangs de la source, doublons confirmés, titres déjà là par clé ou MBID, dates égales),
 * rejouées par la porte (`octave.page` › `mergePlaylist`).
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MusicPlaylistEntry, PendingMusicItem } from "../music";
import { externalTrack, libraryTrack } from "./fixtures";
import { seededRandom } from "./octaveParityKit.parity.test";
import { mergePlaylist } from "./pendingMerge";

type Input = { entries: MusicPlaylistEntry[]; pending: PendingMusicItem[]; playlistId: string };
const MBID = (n: number) => `${String(n).padStart(8, "0")}-0000-4000-8000-000000000000`;
const mbids = (rand: () => number) => ({ recording: rand() < 0.3 ? MBID(Math.floor(rand() * 4)) : null, release: null, releaseGroup: null, artists: [] });

function cases(): ParityInput<Input>[] {
  const out: ParityInput<Input>[] = [];
  for (let seed = 1; seed <= 40; seed += 1) {
    const rand = seededRandom(seed * 3_331);
    const ranked = rand() < 0.5;
    const entries: MusicPlaylistEntry[] = Array.from({ length: Math.floor(rand() * 7) }, (_, i) => ({
      entryId: `e${i}`, position: Math.floor(rand() * 10), track: libraryTrack(`l${i % 5}`, { mbids: mbids(rand) }),
      ...(ranked && rand() < 0.85 ? { sourceIndex: Math.floor(rand() * 12) } : {}),
    }) as MusicPlaylistEntry);
    const pending: PendingMusicItem[] = Array.from({ length: Math.floor(rand() * 7) }, (_, i) => {
      const own = rand() < 0.15 && entries[0];
      return {
        operationId: `op${i}`, externalId: `x${i}`, kind: rand() < 0.85 ? "playlistAdd" : "like",
        playlistId: rand() < 0.85 ? "pl" : "autre", position: rand() < 0.6 ? Math.floor(rand() * 9) : null,
        track: own ? entries[0]!.track : externalTrack("demo", `x${i % 4}`, { mbids: mbids(rand) }),
        state: rand() < 0.15 ? "failed" : "pending", createdAt: Math.floor(rand() * 3),
        ...(rand() < 0.4 ? { sourceIndex: Math.floor(rand() * 12) } : {}),
        ...(rand() < 0.15 ? { duplicate: true } : {}),
        ...(rand() < 0.15 ? { imported: true as const } : {}),
      } as PendingMusicItem;
    });
    out.push({ name: `playlist n° ${seed}`, input: { entries, pending, playlistId: "pl" } });
  }
  return out;
}

describe("parité — une playlist et ses attentes", () => {
  parityCases("octave/merge-playlist.cases.json", cases(), ({ entries, pending, playlistId }) => mergePlaylist(entries, pending, playlistId));
});
