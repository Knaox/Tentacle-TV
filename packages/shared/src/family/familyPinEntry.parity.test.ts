/**
 * Parité du pavé du code PIN avec le cœur Rust (`family/pin_entry.rs`, et sa
 * lecture des dates `family/iso_date.rs`) — cas communs
 * `core/parity/family/pinEntry.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  PIN_DIGITS, PIN_ENTRY_START, erasePinDigit, pinEntryFor, pinLockLapsed, pinLockRemainingMs, pinRefused, pressPinDigit,
  type PinDigit, type PinEntry,
} from "./familyPinEntry";
import type { ProfileRefusal } from "./familyProfileRefusal";

type Op =
  | { op: "dateParse"; text: string }
  | { op: "pinEntryFor"; lockedUntil: string | null; now: number }
  | { op: "press"; entry: PinEntry; digit: PinDigit }
  | { op: "erase"; entry: PinEntry }
  | { op: "refused"; entry: PinEntry; refusal: ProfileRefusal }
  | { op: "lock"; entry: PinEntry; now: number }
  | { op: "sequence"; keys: string[] };

const NOW = Date.parse("2026-11-12T15:00:00.000Z");
const INPUTS: ParityInput<Op>[] = [];
const add = (name: string, input: Op) => INPUTS.push({ name, input });

// Les dates que le cœur lit : le format d'ECMAScript AVEC fuseau, ou une date seule.
const DATES = [
  "2026-11-12T15:00:00.000Z", "2026-11-12T15:00:00Z", "2026-11-12T15:00Z", "2026-11-12T15:00:00.5Z", "2026-11-12T15:00:00.123456Z",
  "2026-11-12T16:00:00+01:00", "2026-11-12T09:30:00.250-05:30", "2026-11-12T24:00:00Z", "2026-11-12", "2026-11", "2026",
  "1970-01-01T00:00:00.000Z", "1969-12-31T23:59:59.999Z", "2000-02-29T12:00:00Z", "2100-03-01T00:00:00Z", "+002026-11-12T15:00:00Z",
  "-000001-01-01T00:00:00Z", "0001-01-01T00:00:00Z", "9999-12-31T23:59:59.999Z", "2026-11-12T15:00:00+0100", "2026-11-12T15:00:00.5+0530",
  "2026-11-12T15:00:00z", "2026-11-12t15:00:00Z", "2026-11-12T15:00:00-0000", "2026-02-30", "2026-02-30T00:00:00Z", "2026-11-31T00:00:00Z",
  "", "demain", "2026-13-01", "2026-00-10", "2026-11-00", "2026-11-12T25:00:00Z", "2026-11-12T24:00:01Z", "2026-11-12T15:60:00Z",
  "2026-11-12T15:00:60Z", "2026-11-12T15:00:00.Z", "2026-11-12T15:00:00+2400", "2026-11-12T15:00:00+0160", "2026-11-12T15:00:00+01", "2026-11-12T15:00:00 Z",
  "2026-11-12T15:00:00,5Z", "2026-11-12T1:00:00Z", "2026-11-12T15Z", "20261112T150000Z", "-000000-01-01T00:00:00Z",
];
for (const text of DATES) add(`Date.parse — « ${text} »`, { op: "dateParse", text });

const LOCKS = [null, "", "2026-11-12T15:00:00.000Z", "2026-11-12T15:00:00.001Z", "2026-11-12T14:59:59.999Z", "2026-11-12T16:00:00+01:00", "pas une date"];
for (const lockedUntil of LOCKS) add(`pinEntryFor — ${JSON.stringify(lockedUntil)}`, { op: "pinEntryFor", lockedUntil, now: NOW });

const ENTRIES: PinEntry[] = [
  PIN_ENTRY_START,
  { ...PIN_ENTRY_START, digits: "1" },
  { ...PIN_ENTRY_START, digits: "123" },
  { ...PIN_ENTRY_START, digits: "1234", phase: "checking" },
  { ...PIN_ENTRY_START, digits: "", phase: "wrong", attemptsLeft: 3 },
  { ...PIN_ENTRY_START, digits: "12", phase: "wrong", attemptsLeft: 0 },
  ...LOCKS.map((lockedUntil): PinEntry => ({ ...PIN_ENTRY_START, phase: "locked", lockedUntil })),
];
const REFUSALS: ProfileRefusal[] = [
  { kind: "pinInvalid", attemptsLeft: 2 },
  { kind: "pinInvalid", attemptsLeft: 0 },
  { kind: "locked", until: "2026-11-12T15:15:00.000Z" },
  { kind: "locked", until: null },
  { kind: "pinRequired" },
  { kind: "unavailable" },
  { kind: "disabled", code: "family.guests_disabled" },
  { kind: "failed", code: null },
  { kind: "offline" },
];
ENTRIES.forEach((entry, index) => {
  for (const digit of ["7", "0"] as const) add(`un chiffre (${digit}) — pavé ${index}`, { op: "press", entry, digit });
  add(`effacer — pavé ${index}`, { op: "erase", entry });
  add(`blocage — pavé ${index}`, { op: "lock", entry, now: NOW });
  REFUSALS.forEach((refusal, at) => add(`refus ${at} — pavé ${index}`, { op: "refused", entry, refusal }));
});
add("une saisie entière, avec un retour arrière", { op: "sequence", keys: ["1", "2", "<", "3", "4", "5", "6"] });
add("un cinquième chiffre n'envoie rien", { op: "sequence", keys: ["9", "9", "9", "9", "9", "<"] });

function run(input: Op): unknown {
  switch (input.op) {
    case "dateParse": {
      const at = Date.parse(input.text);
      return Number.isFinite(at) ? at : null;
    }
    case "pinEntryFor": return pinEntryFor(input.lockedUntil, input.now);
    case "press": return pressPinDigit(input.entry, input.digit);
    case "erase": return erasePinDigit(input.entry);
    case "refused": return pinRefused(input.entry, input.refusal);
    case "lock": return { lapsed: pinLockLapsed(input.entry, input.now), remainingMs: pinLockRemainingMs(input.entry, input.now) };
    case "sequence": {
      let entry = PIN_ENTRY_START;
      const submitted: string[] = [];
      for (const key of input.keys) {
        if (key === "<") { entry = erasePinDigit(entry); continue; }
        const pressed = pressPinDigit(entry, key as PinDigit);
        entry = pressed.entry;
        if (pressed.submit !== null) submitted.push(pressed.submit);
      }
      return { entry, submitted, digits: PIN_DIGITS };
    }
  }
}

describe("pavé du code PIN — parité", () => {
  parityCases("family/pinEntry.cases.json", INPUTS, run);
});
