/**
 * VFF ≠ VFQ et « forcés uniquement » sur de VRAIS relevés (retours du 06/12) : les `MediaStreams`
 * d'un Jellyfin 10.11 pour neuf MKV de banc, dans `core/parity/playback/tracks.realStreams.cases.json`
 * — le tableau commun au moteur Rust (`tracks/tests/real_streams.rs`), qui y vérifie en plus la
 * piste que mpv joue. Ici : la règle du web et du mobile choisit les mêmes index de Jellyfin.
 *
 * Les pistes partent comme `useServerTrackPrefs` les envoie : le titre est `Title` puis `DisplayTitle`.
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { resolveMediaTracks, type LibraryPreference } from "./preferences";

interface Stream {
  Index: number;
  Type: string;
  Language?: string;
  Title?: string;
  DisplayTitle?: string;
  IsDefault?: boolean;
  IsForced?: boolean;
}

interface Case {
  name: string;
  input: { pref: LibraryPreference; mediaStreams: Stream[] };
  expected: { audioIndex: number | null; subtitleIndex: number | null };
}

const file = join(__dirname, "..", "..", "..", "core", "parity", "playback", "tracks.realStreams.cases.json");
const { cases } = JSON.parse(readFileSync(file, "utf8")) as { cases: Case[] };
const title = (s: Stream) => [s.Title, s.DisplayTitle].filter(Boolean).join(" ");

describe("pistes sur relevés réels de Jellyfin", () => {
  it("neuf fichiers, quatre préférences chacun", () => {
    expect(cases).toHaveLength(36);
  });

  it.each(cases)("$name", ({ input, expected }) => {
    const streams = input.mediaStreams;
    const resolved = resolveMediaTracks(
      input.pref,
      streams.filter((s) => s.Type === "Audio")
        .map((s) => ({ index: s.Index, language: s.Language, isDefault: s.IsDefault, title: title(s) })),
      streams.filter((s) => s.Type === "Subtitle")
        .map((s) => ({ index: s.Index, language: s.Language, isForced: s.IsForced, title: title(s) })),
    );
    expect(resolved).toEqual({ audioIndex: expected.audioIndex, subtitleIndex: expected.subtitleIndex });
  });
});
