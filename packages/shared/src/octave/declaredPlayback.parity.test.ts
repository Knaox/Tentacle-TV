/**
 * Parité de l'écoute DÉCLARÉE aux sessions en cours avec le cœur Rust
 * (`core/crates/tentacle-core/src/octave/declared.rs`) — cas communs
 * `core/parity/octave/declared.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MusicTrack } from "../music";
import { declaredPlaybackOf, shouldRedeclare, type LastDeclared } from "./declaredPlayback";
import { externalTrack, libraryTrack } from "./fixtures";
import { INITIAL_SNAPSHOT, type PlayerPhase } from "./playerState";

interface Input {
  track: MusicTrack | null;
  phase: PlayerPhase;
  positionMs: number;
  positionDurationMs: number | null;
  durationMs: number | null;
  last: LastDeclared | null;
  now: number;
}

const lib = libraryTrack("abc");
const ext = (overrides: Partial<MusicTrack>) => externalTrack("sillon", "yt:1", overrides);
const said = (positionMs: number, isPaused: boolean, at: number, key = lib.key, durationMs: number | undefined = 200_000): LastDeclared =>
  ({ state: { key, title: "t", positionMs, isPaused, ...(durationMs === undefined ? {} : { durationMs }) }, at });
const base: Input = { track: lib, phase: "playing", positionMs: 12_345.9, positionDurationMs: null, durationMs: null, last: null, now: 100_000 };

const INPUTS: ParityInput<Input>[] = [
  { name: "bibliothèque, en lecture, jamais déclaré", input: base },
  { name: "rien ne joue, jamais déclaré", input: { ...base, track: null } },
  { name: "rien ne joue, après une déclaration", input: { ...base, track: null, last: said(0, false, 90_000) } },
  { name: "rien ne joue, déjà dit", input: { ...base, track: null, last: { state: null, at: 90_000 } } },
  ...(["idle", "starting", "paused", "stalled", "ended", "error"] as const).map((phase) => ({ name: `phase « ${phase} »`, input: { ...base, phase, last: said(12_000, false, 99_700) } })),
  { name: "durée de la barre d'abord", input: { ...base, positionDurationMs: 111_000, durationMs: 222_000 } },
  { name: "durée de l'instantané ensuite", input: { ...base, durationMs: 222_000 } },
  { name: "durée nulle de la barre : pas de durée déclarée", input: { ...base, positionDurationMs: 0, durationMs: 222_000 } },
  { name: "titre sans durée", input: { ...base, track: { ...lib, durationMs: null } } },
  { name: "position négative", input: { ...base, positionMs: -40.2 } },
  { name: "extension : pochette du serveur", input: { ...base, track: ext({ artworkUrl: "/api/plugins/sillon/art/1" }) } },
  { name: "extension : pochette https", input: { ...base, track: ext({ artworkUrl: "HTTPS://img.example.com/a b.jpg".replace(" ", "%20") }) } },
  { name: "extension : pochette http refusée", input: { ...base, track: ext({ artworkUrl: "http://img.example.com/a.jpg" }) } },
  { name: "extension : pochette avec « .. » refusée", input: { ...base, track: ext({ artworkUrl: "/api/../secret" }) } },
  { name: "extension : pochette avec une espace refusée", input: { ...base, track: ext({ artworkUrl: "https://img.example.com/a b.jpg" }) } },
  { name: "extension : pochette https sans chemin refusée", input: { ...base, track: ext({ artworkUrl: "https://img.example.com" }) } },
  { name: "extension : pochette https sans hôte refusée", input: { ...base, track: ext({ artworkUrl: "https:///a.jpg" }) } },
  { name: "extension : pas de pochette", input: { ...base, track: ext({ artworkUrl: null }) } },
  { name: "bibliothèque : sa pochette n'est pas déclarée", input: { ...base, track: { ...lib, artworkUrl: "/api/music/art/1" } } },
  { name: "titre en attente avec un identifiant : pas un élément de la bibliothèque", input: { ...base, track: { ...lib, availability: "pending" } } },
  { name: "titre vide : rien à déclarer", input: { ...base, track: { ...lib, title: "  \n" } } },
  { name: "titre long : coupé à 300", input: { ...base, track: { ...lib, title: ` ${"é".repeat(400)} ` } } },
  { name: "plusieurs artistes, un sans nom", input: { ...base, track: { ...lib, artists: [{ name: "A", mbid: null, jellyfinId: null }, { name: "", mbid: null, jellyfinId: null }, { name: "B", mbid: null, jellyfinId: null }] } } },
  { name: "aucun artiste, pas d'album", input: { ...base, track: { ...lib, artists: [], album: null } } },
  { name: "album au nom vide", input: { ...base, track: { ...lib, album: { title: " ", mbid: null, jellyfinId: null } } } },
  { name: "clé longue : coupée à 512", input: { ...base, track: { ...lib, key: `jf:${"k".repeat(600)}` } } },
  { name: "même état, avant le battement : rien à redire", input: { ...base, positionMs: 12_300, last: said(12_000, false, 99_700) } },
  { name: "battement atteint", input: { ...base, positionMs: 27_000, last: said(12_000, false, 85_000) } },
  { name: "saut au-delà de l'écart", input: { ...base, positionMs: 60_000, last: said(12_000, false, 99_700) } },
  { name: "écart exactement à la limite", input: { ...base, positionMs: 14_300, last: said(12_000, false, 99_700) } },
  { name: "en pause : la position attendue ne bouge pas", input: { ...base, phase: "paused", positionMs: 12_000, last: said(12_000, true, 95_000) } },
  { name: "pause → lecture", input: { ...base, last: said(12_345, true, 99_900) } },
  { name: "autre titre", input: { ...base, last: said(12_345, false, 99_900, "jf:other") } },
  { name: "durée changée", input: { ...base, last: said(12_345, false, 99_900, lib.key, 180_000) } },
  { name: "durée apparue", input: { ...base, last: said(12_345, false, 99_900, lib.key, undefined) } },
];

describe("écoute déclarée d'Octave — parité", () => {
  parityCases("octave/declared.cases.json", INPUTS, (input) => {
    const state = declaredPlaybackOf(
      { ...INITIAL_SNAPSHOT, current: input.track, phase: input.phase, durationMs: input.durationMs },
      { positionMs: input.positionMs, durationMs: input.positionDurationMs, running: input.phase === "playing" },
    );
    return { state, redeclare: shouldRedeclare(input.last, state, input.now) };
  });
});
