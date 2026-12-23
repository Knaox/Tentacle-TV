/**
 * Parité de l'accès du compte (contrat, règle des plages horaires, page du
 * compte bloqué) avec le cœur Rust
 * (`core/crates/tentacle-core/src/accounts/access/`) — cas communs
 * `core/parity/accounts/access.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { AccessScheduleDto } from "../userRights/userRightsContract";
import {
  ACCOUNT_ACCESS_CLOSE_CODE, ACCOUNT_ACCESS_ERROR, ACCOUNT_ACCESS_ROUTE, ACCOUNT_CONNECT_REFUSALS, accountAccessRefusalOf,
  accountConnectRefusalOf, isBlockedAccountAccess, type AccountAccessBlocked,
} from "./accountAccessContract";
import {
  accountAccessOf, isWithinSchedules, nextScheduleChange, nextScheduleOpening, reachedLoginAttempts, sameAccountAccess,
  scheduleCoversWeekday, type AccountAccessPolicy, type ZoneOffset,
} from "./accountAccessRule";
import { ACCESS_DAY_ORDER, accountAccessView, scheduleLines } from "./accountAccessView";

interface ZoneSpec { offsetMinutes: number; changes: { at: number; offsetMinutes: number }[] }
type Op =
  | { op: "contract" }
  | { op: "covers"; day: string }
  | { op: "schedules"; schedules: AccessScheduleDto[]; now: number; zone: ZoneSpec }
  | { op: "access"; policy: AccountAccessPolicy; now: number; zone: ZoneSpec }
  | { op: "body"; body?: unknown }
  | { op: "view"; blocked: AccountAccessBlocked; now: number; zone: ZoneSpec };

/** Le fuseau d'un cas : un décalage, et ses changements d'heure. */
const zoneOf = (spec: ZoneSpec): ZoneOffset => (ms) => [...spec.changes].reverse().find((change) => change.at <= ms)?.offsetMinutes ?? spec.offsetMinutes;

const INPUTS: ParityInput<Op>[] = [{ name: "le contrat", input: { op: "contract" } }];
const add = (name: string, input: Op) => INPUTS.push({ name, input });
const slot = (dayOfWeek: string, startHour: number, endHour: number) => ({ dayOfWeek, startHour, endHour }) as AccessScheduleDto;

for (const day of [...ACCESS_DAY_ORDER, "Ailleurs"]) add(`jour couvert — ${day}`, { op: "covers", day });

// Jeudi 12/11/2026 15 h UTC ; le changement d'heure d'hiver de Paris tombe le 25/10/2026 à 1 h UTC.
const NOW = Date.parse("2026-11-12T15:00:00.000Z");
const DST = Date.parse("2026-10-25T01:00:00.000Z");
const ZONES: ZoneSpec[] = [
  { offsetMinutes: 0, changes: [] }, { offsetMinutes: 60, changes: [] }, { offsetMinutes: -330, changes: [] }, { offsetMinutes: 765, changes: [] },
  { offsetMinutes: 120, changes: [{ at: DST, offsetMinutes: 60 }] },
];
const SCHEDULES: AccessScheduleDto[][] = [
  [], [slot("Everyday", 8, 20)], [slot("Weekday", 17, 21.5), slot("Weekend", 9, 22)], [slot("Sunday", 24, 24)], [slot("Thursday", 16, 16)],
  [slot("Everyday", 0, 24)], [slot("Saturday", 20, 24), slot("Sunday", 0, 2)], [slot("Friday", 6.25, 7.75)], [slot("Everyday", 20, 8)], [slot("Monday", 23.5, 24)],
];
const INSTANTS = [NOW, NOW + 3_600_000, Date.parse("2026-11-12T16:00:00.000Z"), Date.parse("2026-11-14T23:59:59.999Z"), Date.parse("2026-11-15T00:00:00.000Z"), DST - 3 * 3_600_000, DST + 1];
SCHEDULES.forEach((schedules, s) => ZONES.forEach((zone, z) => {
  for (const now of z === 4 ? INSTANTS : INSTANTS.slice(0, s % 2 === 0 ? 3 : 5)) add(`plages ${s}, fuseau ${z}, instant ${now - NOW}`, { op: "schedules", schedules, now, zone });
}));

const POLICIES: AccountAccessPolicy[] = [
  { readable: false, isDisabled: true, accessSchedules: SCHEDULES[3] },
  { readable: true, isDisabled: true, accessSchedules: [] },
  { readable: true, isDisabled: true, accessSchedules: [], invalidLoginAttemptCount: 3, loginAttemptsBeforeLockout: 3 },
  { readable: true, isDisabled: true, accessSchedules: [], invalidLoginAttemptCount: 2, loginAttemptsBeforeLockout: 3 },
  { readable: true, isDisabled: true, accessSchedules: [], invalidLoginAttemptCount: 9, loginAttemptsBeforeLockout: -1 },
  { readable: true, isDisabled: true, accessSchedules: [], invalidLoginAttemptCount: 9, loginAttemptsBeforeLockout: 0 },
  { readable: true, isDisabled: false, accessSchedules: [] },
  { readable: true, isDisabled: false, accessSchedules: SCHEDULES[1] },
  { readable: true, isDisabled: false, accessSchedules: [{ ...slot("Thursday", 18, 22), Id: 4, UserId: "x" } as AccessScheduleDto, slot("Friday", 8, 9)] },
  { readable: true, isDisabled: false, accessSchedules: SCHEDULES[3] },
];
POLICIES.forEach((policy, index) => { for (const zone of [ZONES[0], ZONES[1]]) add(`accès — politique ${index}, fuseau ${zone.offsetMinutes}`, { op: "access", policy, now: NOW, zone }); });

const BLOCKED: AccountAccessBlocked[] = [
  { state: "disabled" }, { state: "disabled", lockedOut: true }, { state: "disabled", lockedOut: false },
  { state: "outsideSchedule", schedules: [], nextOpening: null },
  { state: "outsideSchedule", schedules: SCHEDULES[3], nextOpening: null },
  { state: "outsideSchedule", schedules: [slot("Weekend", 9, 22), slot("Weekday", 17, 21.5), slot("Monday", 6, 7.25), slot("Ailleurs", 1, 2), slot("Friday", 22, 30), slot("Sunday", 24, 24), slot("Tuesday", 9, 8)], nextOpening: NOW + 2 * 3_600_000 },
  { state: "outsideSchedule", schedules: SCHEDULES[1], nextOpening: Date.parse("2026-11-13T08:00:00.000Z") },
  { state: "outsideSchedule", schedules: SCHEDULES[1], nextOpening: Date.parse("2026-11-16T08:00:00.000Z") },
  { state: "outsideSchedule", schedules: SCHEDULES[1], nextOpening: NOW - 1 },
];
BLOCKED.forEach((blocked, index) => { for (const zone of [ZONES[0], ZONES[3], ZONES[2]]) add(`page — état ${index}, fuseau ${zone.offsetMinutes}`, { op: "view", blocked, now: NOW, zone }); });
const BODIES: unknown[] = [
  ...BLOCKED.map((blocked) => ({ error: ACCOUNT_ACCESS_ERROR, ...blocked })), ...BLOCKED.slice(0, 3),
  { error: ACCOUNT_ACCESS_ERROR, state: "allowed" }, { error: ACCOUNT_ACCESS_ERROR, state: "disabled", lockedOut: "oui" }, { error: "autre", state: "disabled" },
  { error: ACCOUNT_ACCESS_ERROR, state: "outsideSchedule", schedules: "x", nextOpening: null }, { error: ACCOUNT_ACCESS_ERROR, state: "outsideSchedule", schedules: [] },
  ...ACCOUNT_CONNECT_REFUSALS.map((code) => ({ message: "Refusé", code })), { code: "account_max_sessions", maxSessions: 2 }, { code: "account_max_sessions", maxSessions: "2", message: 4 },
  { code: "autre" }, { code: 3 }, null, "texte", 42, [], [{ error: ACCOUNT_ACCESS_ERROR }],
];
BODIES.forEach((body, index) => add(`corps de refus ${index}`, { op: "body", body }));

function run(input: Op): unknown {
  switch (input.op) {
    case "contract": return { route: ACCOUNT_ACCESS_ROUTE, error: ACCOUNT_ACCESS_ERROR, closeCode: ACCOUNT_ACCESS_CLOSE_CODE, refusals: ACCOUNT_CONNECT_REFUSALS, days: ACCESS_DAY_ORDER };
    case "covers": return [0, 1, 2, 3, 4, 5, 6].map((weekday) => scheduleCoversWeekday(input.day as never, weekday));
    case "schedules": {
      const zone = zoneOf(input.zone);
      return {
        within: isWithinSchedules(input.schedules, input.now, zone), change: nextScheduleChange(input.schedules, input.now, zone),
        opening: nextScheduleOpening(input.schedules, input.now, zone), lines: scheduleLines(input.schedules),
      };
    }
    case "access": {
      const access = accountAccessOf(input.policy, input.now, zoneOf(input.zone));
      return { access, lockedOut: reachedLoginAttempts(input.policy), same: sameAccountAccess(access, { state: "allowed" }) };
    }
    case "body": return { blocked: isBlockedAccountAccess(input.body), refusal: accountAccessRefusalOf(input.body), connect: accountConnectRefusalOf(input.body) };
    case "view": return accountAccessView(input.blocked, input.now, zoneOf(input.zone));
  }
}

describe("accès du compte — parité", () => {
  parityCases("accounts/access.cases.json", INPUTS, run);
});
