/**
 * Parité de la lecture de l'état de visionnage du serveur avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/engine/reconcile.rs`) : `parseUserDataItems`, la part PURE de
 * `reconcile.ts` — `Items`, `UserData`, la position, la date. Les dates portent toutes un fuseau (ou sont
 * illisibles) : sans fuseau, `Date.parse` lit l'heure de l'appareil.
 */
import { describe } from "vitest";
import { parseUserDataItems } from "./reconcile";

import { parityCases } from "@tentacle-tv/core/parity";

type Json = null | boolean | number | string | Json[] | { [key: string]: Json };
/** Le champ n'est pas écrit du tout (`undefined` ne tient pas en JSON). */
const ABSENT = Symbol("absent");
type Field = Json | typeof ABSENT;

function object(fields: Array<[string, Field]>): { [key: string]: Json } {
  const out: { [key: string]: Json } = {};
  for (const [key, value] of fields) if (value !== ABSENT) out[key] = value;
  return out;
}

const userData = (played: Field, position: Field, date: Field): Json =>
  object([["Played", played], ["PlaybackPositionTicks", position], ["LastPlayedDate", date]]);
const item = (id: Field, data: Field): Json => object([["Id", id], ["UserData", data]]);
const label = (value: Field): string => (value === ABSENT ? "absent" : JSON.stringify(value));

const HOUR_TICKS = 36_000_000_000;
const POSITIONS: Field[] = [
  ABSENT, null, 0, 1, 1234, 12.9, 0.4, -5, -0.5, 1e-7, HOUR_TICKS, 3 * HOUR_TICKS + 0.75, 2 ** 53 - 1, 2 ** 53 + 2, 1e18, 1e21, 1e300,
  "1234", "", true, false, [1234], { value: 1234 },
];
const PLAYED: Field[] = [ABSENT, true, false, null, "true", 1, 0, [], {}];
const DATES: Field[] = [
  ABSENT, null, "2026-09-06T10:00:00.000Z", "2026-09-06T10:00:00.0000000Z", "2026-09-06T10:00:00.1234567Z", "2026-09-06T10:00:00Z",
  "2026-09-06T12:00:00+02:00", "2026-09-06T10:00:00.5-05:30", "2026-09-06", "2026-09", "2026", "0001-01-01T00:00:00.0000000Z",
  "9999-12-31T23:59:59.9999999Z", "1970-01-01T00:00:00Z", "1969-12-31T23:59:59.999Z", "+275760-09-13T00:00:00.000Z",
  "+275760-09-13T00:00:00.001Z", "Sun, 06 Sep 2026 10:00:00 GMT", "6 Sep 2026 10:00:00 +0200", "2026-09-06T10:00:00.000Z ",
  " 2026-09-06T10:00:00.000Z", "2026-09-06t10:00:00z", "2026-13-06T10:00:00Z", "2026-09-06T24:00:00Z", "2026-09-06T24:00:01Z",
  "pas une date", "", " ", "Z", 1_757_152_800_000, true, ["2026-09-06T10:00:00.000Z"], { date: "2026-09-06T10:00:00.000Z" },
];
const IDS: Field[] = ["a", "", "item-1", "É😀", ABSENT, null, 42, true, ["a"], { Id: "a" }];
const SEEN = "2026-09-06T10:00:00.000Z";

const INPUTS: Array<{ name: string; input: { raw: Json } }> = [];
const push = (name: string, raw: Json) => INPUTS.push({ name, input: { raw } });

POSITIONS.forEach((position, p) => {
  for (let turn = 0; turn < 3; turn += 1) {
    const played = PLAYED[(p + turn) % PLAYED.length]!;
    const date = DATES[(p * 3 + turn) % DATES.length]!;
    push(`position ${label(position)}, vu ${label(played)}, date ${label(date)}`, { Items: [item("a", userData(played, position, date))] });
  }
});
DATES.forEach((date, d) => {
  for (let turn = 0; turn < 2; turn += 1) {
    const played = PLAYED[(d + turn * 4) % PLAYED.length]!;
    const position = POSITIONS[(d * 2 + turn + 2) % POSITIONS.length]!;
    push(`date ${label(date)}, vu ${label(played)}, position ${label(position)}`, [item("b", userData(played, position, date))]);
  }
});
PLAYED.forEach((played) => push(`vu ${label(played)}, à mi-course`, { Items: [item("c", userData(played, 500, SEEN))] }));
IDS.forEach((id) => {
  push(`identifiant ${label(id)}, dans Items`, { Items: [item(id, userData(true, 0, SEEN))] });
  push(`identifiant ${label(id)}, liste nue`, [item(id, userData(false, 77, ABSENT))]);
});
const SHAPES: Json[] = [
  null, 5, "x", true, [], [{ Id: "a" }], {}, { Id: "a" }, { id: "a", UserData: { Played: true } }, { Id: "a", userData: { Played: true } },
  { Id: "a", UserData: null }, { Id: "a", UserData: [] }, { Id: "a", UserData: [{ Played: true }] }, { Id: "a", UserData: "x" },
  { Id: "a", UserData: 5 }, { Id: "a", UserData: true }, { Id: "a", UserData: {} }, { Id: "a", UserData: { UserData: { Played: true } } },
  { Id: "a", UserData: { played: true, playbackPositionTicks: 9, lastPlayedDate: SEEN } },
  { Id: "a", Name: "Film", Type: "Movie", UserData: { Played: true, PlayCount: 2, IsFavorite: false, Key: "k", PlaybackPositionTicks: 0, LastPlayedDate: SEEN } },
];
SHAPES.forEach((shape) => push(`un titre de la forme ${JSON.stringify(shape)}`, { Items: [shape] }));
const SOME = item("a", userData(true, 0, SEEN));
const WRAPPERS: Json[] = [
  null, true, 5, "n'importe quoi", "", [], {}, { Items: null }, { Items: {} }, { Items: "x" }, { Items: 3 }, { Items: [] }, { items: [SOME] },
  { Items: [SOME], TotalRecordCount: 1, StartIndex: 0 }, { Items: { 0: SOME, length: 1 } }, [[SOME]], [SOME, null, 5, [SOME], "x"],
  { Items: [SOME, SOME] }, { Items: [item("z", userData(false, 30, ABSENT)), item("a", ABSENT), item("m", userData(true, 99, SEEN))] },
  { Data: { Items: [SOME] } },
  {
    Items: [
      { Id: "a", UserData: { Played: true, PlaybackPositionTicks: 0, LastPlayedDate: "2026-09-06T10:00:00.000Z" } },
      { Id: "b", UserData: { Played: false, PlaybackPositionTicks: 1234 } },
      { UserData: { Played: true } },
      { Id: "c", UserData: { PlaybackPositionTicks: -5, LastPlayedDate: "pas une date" } },
    ],
  },
  [{ Id: "x" }],
];
WRAPPERS.forEach((raw) => push(`une réponse de la forme ${JSON.stringify(raw).slice(0, 80)}`, raw));

describe("état de visionnage du serveur — parité", () => {
  parityCases("offline/engine.parseUserDataItems.cases.json", INPUTS, (input) => parseUserDataItems(input.raw));
});
