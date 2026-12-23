/**
 * Parité du contrôle parental de la Famille avec le cœur Rust
 * (`family/parental.rs`) — cas communs `core/parity/family/parental.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { AccessScheduleDto } from "../userRights/userRightsContract";
import { effectiveGuestParental, intersectSchedules, type GuestParentalCeiling, type GuestParentalControls } from "./familyParental";
import { isParentalNone } from "./familyRoles";

type Op =
  | { op: "intersectSchedules"; a: AccessScheduleDto[]; b: AccessScheduleDto[] }
  | { op: "effectiveGuestParental"; ceiling: GuestParentalCeiling; wanted: GuestParentalControls }
  | { op: "isParentalNone"; controls: GuestParentalControls };

const INPUTS: ParityInput<Op>[] = [];
const add = (name: string, input: Op) => INPUTS.push({ name, input });
const slot = (dayOfWeek: AccessScheduleDto["dayOfWeek"], startHour: number, endHour: number): AccessScheduleDto => ({ dayOfWeek, startHour, endHour });

const SCHEDULES: AccessScheduleDto[][] = [
  [],
  [slot("Everyday", 8, 20)],
  [slot("Weekday", 17, 21.5), slot("Weekend", 9, 22)],
  [slot("Monday", 0, 24), slot("Monday", 6, 12)],
  [slot("Saturday", 20, 23), slot("Sunday", 7.5, 9)],
  [slot("Weekend", 22, 24)],
  [slot("Everyday", 20, 8)],
  [slot("Wednesday", 12, 12)],
];
SCHEDULES.forEach((a, i) => SCHEDULES.forEach((b, j) => add(`intersectSchedules — ${i} ∩ ${j}`, { op: "intersectSchedules", a, b })));

const NONE: GuestParentalControls = { maxParentalRating: null, maxParentalSubRating: null, blockUnratedItems: [], blockedTags: [], accessSchedules: [] };
const WANTED: GuestParentalControls[] = [
  NONE,
  { ...NONE, maxParentalRating: 12 },
  { ...NONE, maxParentalRating: 12, maxParentalSubRating: 1 },
  { ...NONE, maxParentalRating: 16, maxParentalSubRating: 0, blockUnratedItems: ["Movie", "Series"], blockedTags: ["Horreur", " gore "] },
  { ...NONE, maxParentalRating: 0, accessSchedules: SCHEDULES[2] },
  { ...NONE, maxParentalSubRating: 3, blockedTags: ["horreur", "Violence"], accessSchedules: SCHEDULES[5] },
];
const CEILINGS: GuestParentalCeiling[] = [
  { ...NONE, allowedTags: [] },
  { ...NONE, maxParentalRating: 12, maxParentalSubRating: 2, allowedTags: ["Famille"] },
  { ...NONE, maxParentalRating: 12, allowedTags: [] },
  { ...NONE, maxParentalRating: 10, blockUnratedItems: ["Movie", "Book"], blockedTags: ["GORE", "Horreur"], accessSchedules: SCHEDULES[1], allowedTags: ["Enfants", "Famille"] },
  { ...NONE, maxParentalRating: 18, maxParentalSubRating: 0, accessSchedules: SCHEDULES[4], allowedTags: [] },
];
CEILINGS.forEach((ceiling, i) => WANTED.forEach((wanted, j) => add(`effectiveGuestParental — plafond ${i}, voulu ${j}`, { op: "effectiveGuestParental", ceiling, wanted })));
WANTED.forEach((controls, index) => add(`isParentalNone — ${index}`, { op: "isParentalNone", controls }));
add("isParentalNone — une sous-note seule ne restreint rien", { op: "isParentalNone", controls: { ...NONE, maxParentalSubRating: 2 } });
add("isParentalNone — une plage", { op: "isParentalNone", controls: { ...NONE, accessSchedules: SCHEDULES[1] } });

function run(input: Op): unknown {
  switch (input.op) {
    case "intersectSchedules": return intersectSchedules(input.a, input.b);
    case "effectiveGuestParental": return effectiveGuestParental(input.ceiling, input.wanted);
    case "isParentalNone": return isParentalNone(input.controls);
  }
}

describe("contrôle parental de la Famille — parité", () => {
  parityCases("family/parental.cases.json", INPUTS, run);
});
