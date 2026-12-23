/**
 * Parité des sessions en direct avec le cœur Rust
 * (`core/crates/tentacle-core/src/admin/sessions.rs`) — cas communs
 * `core/parity/admin/sessions.cases.json`.
 */
import { describe } from "vitest";
import { parityCases } from "@tentacle-tv/core/parity";
import type { ServerCapability } from "../serverCapabilities/serverCapabilities";
import type { AdminSessionDto } from "../types/adminSessionsDto";
import { deliveryOf } from "./delivery";
import { listeningLine, sessionOffersMessage } from "./listening";
import { nowPlayingTitle } from "./nowPlaying";

const item = (over: Record<string, unknown> = {}) => ({ itemId: "i", name: "Dune", type: "Movie", imageItemId: "i", ...over });
const SESSIONS: Array<[string, Record<string, unknown>]> = [
  ["film en direct", { playMethod: "DirectPlay", transcoding: null, nowPlaying: item(), source: null }],
  ["remux", { playMethod: "Transcode", transcoding: { isVideoDirect: true, isAudioDirect: true }, nowPlaying: item(), source: null }],
  ["son converti", { playMethod: "Transcode", transcoding: { isVideoDirect: true, isAudioDirect: false }, nowPlaying: item(), source: null }],
  ["vidéo convertie", { playMethod: "Transcode", transcoding: { isVideoDirect: false, isAudioDirect: true }, nowPlaying: item(), source: null }],
  ["transcodage sans description", { playMethod: "Transcode", transcoding: null, nowPlaying: item(), source: null }],
  ["musique transcodée", { playMethod: "Transcode", transcoding: null, nowPlaying: item({ type: "Audio" }), source: null }],
  ["musique avec vidéo déclarée", { playMethod: "Transcode", transcoding: null, nowPlaying: item({ type: "Audio" }), source: { videoCodec: null } }],
  ["musique convertie", { playMethod: "Transcode", transcoding: { isVideoDirect: false, isAudioDirect: false }, nowPlaying: item({ type: "AudioBook" }), source: null }],
  ["flux direct", { playMethod: "DirectStream", transcoding: null, nowPlaying: item(), source: null }],
];
const ITEMS: Array<[string, Record<string, unknown>]> = [
  ["film", item({ name: " Dune " })],
  ["épisode d'une série", item({ type: "Episode", name: "Pilot", seriesName: "Breaking Bad", seasonNumber: 1, episodeNumber: 1 })],
  ["épisode générique", item({ type: "Episode", name: "Episode 3", seriesName: "Bebop", seasonNumber: 1, episodeNumber: 3 })],
  ["épisode « Ép. 3 »", item({ type: "Episode", name: "ÉPISODE 3", seriesName: "Bebop", seasonNumber: 2 })],
  ["épisode « ep.4 »", item({ type: "Episode", name: "ep.4", seriesName: "", episodeNumber: 4 })],
  ["épisode sans série ni numéro", item({ type: "Episode", name: "Spécial", seriesName: undefined })],
  ["épisode sans nom", item({ type: "Episode", name: "", seriesName: "Bebop", seasonNumber: 0, episodeNumber: 0 })],
  ["épisode sans série", item({ type: "Episode", name: "Pilot", seasonNumber: 1, episodeNumber: 2 })],
  ["épisode générique sans série", item({ type: "Episode", name: "Episode 2", seasonNumber: 1, episodeNumber: 2 })],
  ["musique", item({ type: "Audio", name: "Song", artists: " Daft Punk ", album: "Discovery" })],
  ["musique sans album", item({ type: "Audio", name: "Song", artists: "", album: " " })],
  ["extension", item({ type: "Movie", fromExtension: true, artists: "X" })],
];
const ALL: ServerCapability[] = ["admin.sessionStates"];

describe("sessions en direct — parité", () => {
  parityCases(
    "admin/sessions.cases.json",
    [
      ...SESSIONS.flatMap(([name, session]) => [true, false].map((states) => ({ name: `${name}, états ${states}`, input: { kind: "delivery", session, states } }))),
      ...ITEMS.map(([name, nowPlaying]) => ({ name, input: { kind: "item", item: JSON.parse(JSON.stringify(nowPlaying)) } })),
      { name: "rien en lecture", input: { kind: "item", item: null } },
    ],
    (input: { kind: string; session?: Record<string, unknown>; states?: boolean; item?: Record<string, unknown> | null }) => {
      if (input.kind === "delivery") {
        return deliveryOf(input.session as unknown as AdminSessionDto, new Set(input.states ? ALL : []));
      }
      const item = input.item as never;
      return {
        title: item ? nowPlayingTitle(item) : null,
        listening: item ? listeningLine(item) : null,
        offersMessage: sessionOffersMessage(item),
      };
    },
  );
});
