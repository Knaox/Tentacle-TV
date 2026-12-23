/**
 * Parité de la règle « même morceau » et de l'AJOUT GROUPÉ avec le cœur Rust (`core/crates/tentacle-core/src/octave/
 * twins/`) — cas communs `core/parity/octave/title-noise.cases.json` (les textes d'un titre : `matchText`,
 * `stripTitleNoise`, `baseTitle`, `withoutEditionGroups`), `track-twins.cases.json` (`isSameTrack`, dans les deux
 * sens) et `bulk-add.cases.json` (`bulkAddPlan` puis `tracksToAdd`, par la porte).
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { baseTitle, isSameTrack, matchText, stripTitleNoise, withoutEditionGroups, type MatchableTrack } from "../../music";
import type { MusicPlaylistEntry, MusicTrack, PendingMusicItem } from "../../music";
import { seededRandom } from "../octaveParityKit.parity.test";
import { bulkAddPlan, tracksToAdd } from "./bulkRules";

/** Des titres qui éprouvent chaque motif : invités, œuvres d'origine, remasters, versions, langues, blancs, bornes. */
const TITLES = [
  "Song", "song", "Song (Live)", "Song (feat. Someone)", "Song - Remastered 2011", "Song - 2011 Remaster", "Song (feat. X) [Radio Edit]",
  "Song (Remix feat. X)", "Song (Live from Wembley)", "Song (Fromage)", "Song (Mitten im Winter)", "Song (Confession)", "Worth It (feat. X)",
  "Worth It (from Cyberpunk: Edgerunners 2)", "Worth It", "Despacito (con Daddy Yankee)", "despacito", "lovely (with Khalid)", "lovely",
  "Il était une fois (tiré du film « Shrek »)", "il etait une fois", "Imagine (Remasterisé 2010)", "Imagine - Remasterisé 2010", "imagine",
  "Ma Meilleure Ennemie (extrait de la série Arcane League of Legends)", "Ma Meilleure Ennemie - from the series Arcane League of Legends",
  "Ma meilleure ennemie (Dal vivo)", "Ma meilleure ennemie", "L'AMOUR DE MA VIE", "L’AMOUR DE MA VIE", "Rock & Roll", "Rock and Roll",
  "Song ft. Someone", "Song feat Someone", "Song (Featuring X)", "Song [prod. by Y]", "Song (Remastered2011)", "Song ( feat. X",
  "Song (a (feat b)", "Song (feat. X)) extra", "Ünïcödé Café", "Ⅻ Roman", "हिन्दी गाना", "ΣΊΣΥΦΟΣ ΟΔΌΣ", "Song (Acoustic Version)",
  "Song (Acústico)", "Song (KARAOKÉ)", "Song (En Vivo)", "Song (Demo)", "Song (Edit)", "Song (Edition)", "Song - Live", "Song\t(feat.\tX)",
  "Song - tirée du film X", "Song - issue de X", "Song (Bande Originale du film)", "Song (De La Série X)", "Song (aus dem Film)",
  "Song (dalla serie X)", "Song (do filme X)", "Song (da série X)", "Song (de la película X)", "Song (Prod. X)", "Song (production)",
  "Song (Withdrawn)", "Song (Avec Toi)", "Song - feat. X", "Song (feat. X) - Remastered 2011 Version", "!!!", "(feat. X)", "",
  "Song  (  feat.  X  )", "Song [feat. X]", "Song (feat. X]", "Song (Remaster 2010)", "Song (2010 Remaster)", "Song (Live) (feat. X)",
  "Song (Remix) [feat. X]", "Song (Mixtape)", "Song (Liverpool)", "Song (mit X)", "Song (Con Calma)", "Ｆｕｌｌ (ｆｅａｔ． X)", "Song ſ",
  "Kelvin Song", "Song (feat. X)", "Song﻿(feat. X)", "Song\u0085(feat. X)", "Song (ft.X)", "Song (feat.)", "Song (Tirées X)",
  "Song (Issues X)", "Song - Remastered", "Song - 2011 Remastered 2011 Version", "Song -  Remaster", "Song (Live) - from X", "İstanbul",
  "Song - From X\nY", "Song (feat. X)\n", "A feat. B (Live)", "Song (Live at the BBC) [Remastered 2009]", "Song_feat X", "Song (with_x)",
];

const ALBUMS = [
  null, "Greatest Hits", "Greatest Hits (Deluxe Edition)", "Hits 2020", "Hits 2021", "Cyberpunk: Edgerunners 2 (Original Series Score)",
  "Cyberpunk: Edgerunners 2 (Original Series Soundtrack)", "dont smile at me (Expanded Edition)", "dont smile at me", "Album [Explicit]",
  "Album (2016 Remaster)", "Album (Collector's Edition)", "Album (Collectors Edition)", "Album (Bonus Track Version)", "Album (Live)",
  "Album", "Album (Deluxe", "Album [Remastered] (Special)", "Album (Édition spéciale)", "Album (Remasteredx)", "Album (Clean_Version)",
];

const VA = "89ad4ac3-39f7-470e-963a-56509c546377";
const MBIDS = [null, null, null, "4a6428c7-178d-48bb-81ae-7fb1e264da80", "6ad408a2-797a-426c-8ab4-c75481265b1e", VA, ""];
const NAMES = [
  "Queen", "Simon & Garfunkel", "Simon and Garfunkel", "Billie Eilish & Khalid", "Khalid", "Billie Eilish", "Corbin feat. DOUDOU", "Corbin",
  "Various Artists", "VA", "Artistes divers", "Ty Dolla $ign", "Wiz Khalifa", "X Ambassadors", "A x B", "A vs. B", "A / B", "A; B", "A + B",
  "Featurette", "With Confidence", "Ft. Lauderdale Band", "Stromae", "Pomme", "Stromae & Pomme", "", "B", "A", "Andy & Co", "Ⅻ",
];
const DURATIONS = [null, 0, 200_000, 201_500, 202_500, 180_000, -5];
const RECORDINGS = [null, null, null, "15befd0f-2c0c-49f5-b863-d254bbddbe90", "15BEFD0F-2C0C-49F5-B863-D254BBDDBE90", "ed90e969-f95f-40cc-8751-db2c467bf529", ""];

type Rand = () => number;
const pick = <T,>(rand: Rand, list: readonly T[]): T => list[Math.floor(rand() * list.length)] as T;

function artists(rand: Rand) {
  return Array.from({ length: Math.floor(rand() * 3) }, () => ({ name: pick(rand, NAMES), mbid: pick(rand, MBIDS) }));
}

function matchable(rand: Rand, like?: MatchableTrack): MatchableTrack {
  const keep = like !== undefined && rand() < 0.7;
  return {
    title: keep && rand() < 0.5 ? like.title : pick(rand, TITLES),
    artists: keep && rand() < 0.6 ? like.artists : artists(rand),
    albumTitle: keep && rand() < 0.6 ? like.albumTitle : pick(rand, ALBUMS),
    durationMs: keep && rand() < 0.6 ? like.durationMs : pick(rand, DURATIONS),
    recording: pick(rand, RECORDINGS),
    albumArtist: rand() < 0.2 ? pick(rand, NAMES) : rand() < 0.5 ? null : undefined,
  };
}

function twinCases(): ParityInput<{ a: MatchableTrack; b: MatchableTrack }>[] {
  const out: ParityInput<{ a: MatchableTrack; b: MatchableTrack }>[] = [];
  for (let seed = 1; seed <= 400; seed += 1) {
    const rand = seededRandom(seed * 6_271);
    const a = matchable(rand);
    out.push({ name: `paire n° ${seed}`, input: { a, b: matchable(rand, a) } });
  }
  return out;
}

function musicTrack(rand: Rand, keys: readonly string[]): MusicTrack {
  const t = matchable(rand);
  const external = rand() < 0.3 ? { id: pick(rand, ["x1", "x2", "x3"]) } : null;
  return {
    key: pick(rand, keys), jellyfinId: rand() < 0.4 ? pick(rand, ["j1", "j2", "j3", "j4"]) : null, external, title: t.title,
    artists: t.artists, album: t.albumTitle === null ? null : { title: t.albumTitle },
    durationMs: t.durationMs, mbids: { recording: pick(rand, RECORDINGS) },
  } as unknown as MusicTrack;
}

type BulkInput = { tracks: MusicTrack[]; entries: MusicPlaylistEntry[]; pending: PendingMusicItem[]; playlistId: string; skip: string[] };

function bulkCases(): ParityInput<BulkInput>[] {
  const out: ParityInput<BulkInput>[] = [];
  for (let seed = 1; seed <= 120; seed += 1) {
    const rand = seededRandom(seed * 15_485);
    const keys = Array.from({ length: 10 }, (_, i) => `k${i}`);
    const chosen = keys.filter(() => rand() < 0.35);
    const tracks = chosen.map((key) => ({ ...musicTrack(rand, keys), key }) as MusicTrack);
    const entries = Array.from({ length: Math.floor(rand() * 6) }, () => ({ track: musicTrack(rand, keys) }));
    const pending = Array.from({ length: Math.floor(rand() * 3) }, () => ({
      kind: rand() < 0.8 ? "playlistAdd" : "like", playlistId: rand() < 0.7 ? "pl" : "autre", externalId: pick(rand, ["x1", "x2", "x3"]),
      track: musicTrack(rand, keys),
    }));
    const skip = chosen.filter(() => rand() < 0.15);
    out.push({
      name: `ajout groupé n° ${seed}`,
      input: { tracks, entries: entries as unknown as MusicPlaylistEntry[], pending: pending as unknown as PendingMusicItem[], playlistId: "pl", skip },
    });
  }
  return out;
}

describe("parité — même morceau, ajout groupé", () => {
  parityCases(
    "octave/title-noise.cases.json",
    [...TITLES, ...ALBUMS.filter((a): a is string => a !== null)].map((title, i) => ({ name: `titre n° ${i}`, input: title })),
    (title) => ({ text: matchText(title), stripped: stripTitleNoise(title), base: baseTitle(title), edition: withoutEditionGroups(title) }),
  );

  parityCases("octave/track-twins.cases.json", twinCases(), ({ a, b }) => ({ same: isSameTrack(a, b), reverse: isSameTrack(b, a) }));

  parityCases("octave/bulk-add.cases.json", bulkCases(), ({ tracks, entries, pending, playlistId, skip }) => {
    const plan = bulkAddPlan(tracks, entries, pending, playlistId, (t) => !skip.includes(t.key));
    const keys = { fresh: plan.fresh.map((t) => t.key), duplicates: plan.duplicates.map((t) => t.key) };
    const picked = (choice: "all" | "skip" | "cancel") => tracksToAdd(plan, choice)?.map(({ track, duplicate }) => ({ key: track.key, duplicate })) ?? null;
    return { plan: keys, all: picked("all"), skip: picked("skip"), cancel: picked("cancel") };
  });
});
