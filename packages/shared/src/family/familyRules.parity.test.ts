/**
 * Parité des règles pures de la Famille avec le cœur Rust
 * (`core/crates/tentacle-core/src/family/rules/`) : les mêmes entrées, les
 * mêmes réponses — cas communs `core/parity/family/rules.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { FamilyProfileKind, FamilySwitches } from "./familyContract";
import {
  afterPinFailure, canAcceptInvitation, capacityError, defaultProfileColor, effectiveInvitationStatus, guestQuotaBlock,
  inviteBlock, isPickerRequired, isProfileColor, isProfileKindAllowed, isValidPin, pinGate, pinLockDuration, sameUserId,
  type FamilyCounts, type InviteHistory, type PinAttemptState,
} from "./familyRules";
import type { FamilyInvitationStatus } from "./familyProtocol";

type Op =
  | { op: "isValidPin"; value?: unknown }
  | { op: "pinGate"; state: PinAttemptState | null; now: number }
  | { op: "pinLockDuration"; lockCount: number }
  | { op: "afterPinFailure"; state: PinAttemptState | null; now: number }
  | { op: "capacityError"; kind: "member" | "guest"; counts: FamilyCounts }
  | { op: "canAcceptInvitation"; counts: FamilyCounts }
  | { op: "effectiveInvitationStatus"; invitation: { status: FamilyInvitationStatus; expiresAt: number }; now: number }
  | { op: "inviteBlock"; history: InviteHistory; now: number }
  | { op: "guestQuotaBlock"; created: number[]; now: number }
  | { op: "sameUserId"; a: string; b: string }
  | { op: "isProfileColor"; value?: unknown }
  | { op: "defaultProfileColor"; userId: string }
  | { op: "isProfileKindAllowed"; kind: FamilyProfileKind; switches: FamilySwitches }
  | { op: "isPickerRequired"; count: number };

const NOW = 1_794_000_000_000;
const HOUR = 3_600_000;
const DAY = 24 * HOUR;
const INPUTS: ParityInput<Op>[] = [];
const add = (name: string, input: Op) => INPUTS.push({ name, input });

for (const value of ["1234", "0000", "12345", "123", "12a4", "１２３４", " 1234", "1234\n", "", 1234, null, true, ["1234"]]) {
  add(`isValidPin — ${JSON.stringify(value)}`, { op: "isValidPin", value });
}
const STATES: (PinAttemptState | null)[] = [
  null,
  { failures: 0, lockCount: 0, lockedUntil: null },
  { failures: 3, lockCount: 0, lockedUntil: null },
  { failures: 4, lockCount: 0, lockedUntil: null },
  { failures: 4, lockCount: 2, lockedUntil: null },
  { failures: 9, lockCount: 1, lockedUntil: null },
  { failures: 0, lockCount: 1, lockedUntil: NOW + 60_000 },
  { failures: 0, lockCount: 1, lockedUntil: NOW },
  { failures: 2, lockCount: 3, lockedUntil: NOW - 1 },
  { failures: 4, lockCount: 7, lockedUntil: NOW - DAY },
];
STATES.forEach((state, index) => {
  add(`pinGate — état ${index}`, { op: "pinGate", state, now: NOW });
  add(`afterPinFailure — état ${index}`, { op: "afterPinFailure", state, now: NOW });
});
for (const lockCount of [-3, 0, 1, 2, 3, 4, 99]) add(`pinLockDuration — ${lockCount}`, { op: "pinLockDuration", lockCount });

const COUNTS: FamilyCounts[] = [
  { members: 0, guests: 0, pendingInvitations: 0 },
  { members: 2, guests: 2, pendingInvitations: 0 },
  { members: 1, guests: 3, pendingInvitations: 0 },
  { members: 2, guests: 2, pendingInvitations: 1 },
  { members: 4, guests: 0, pendingInvitations: 1 },
  { members: 5, guests: 0, pendingInvitations: 0 },
  { members: 1, guests: 3, pendingInvitations: 1 },
  { members: 0, guests: 2, pendingInvitations: 2 },
];
COUNTS.forEach((counts, index) => {
  add(`capacityError membre — ${index}`, { op: "capacityError", kind: "member", counts });
  add(`capacityError invité — ${index}`, { op: "capacityError", kind: "guest", counts });
  add(`canAcceptInvitation — ${index}`, { op: "canAcceptInvitation", counts });
});

for (const status of ["pending", "accepted", "declined", "cancelled", "expired"] as const) {
  for (const expiresAt of [NOW - 1, NOW, NOW + 1]) {
    add(`effectiveInvitationStatus — ${status}, ${expiresAt - NOW}`, { op: "effectiveInvitationStatus", invitation: { status, expiresAt }, now: NOW });
  }
}

const quiet: InviteHistory = { pendingForInvitee: false, lastDeclinedAt: null, sentInLastDay: [], inviteePendingTotal: 0 };
const spread = (count: number, from: number, step: number) => Array.from({ length: count }, (_, index) => from + index * step);
add("inviteBlock — rien ne s'y oppose", { op: "inviteBlock", history: quiet, now: NOW });
add("inviteBlock — déjà en attente", { op: "inviteBlock", history: { ...quiet, pendingForInvitee: true, lastDeclinedAt: NOW - HOUR }, now: NOW });
add("inviteBlock — refus récent", { op: "inviteBlock", history: { ...quiet, lastDeclinedAt: NOW - 2 * DAY }, now: NOW });
add("inviteBlock — refus de sept jours pile", { op: "inviteBlock", history: { ...quiet, lastDeclinedAt: NOW - 7 * DAY }, now: NOW });
add("inviteBlock — refus ancien", { op: "inviteBlock", history: { ...quiet, lastDeclinedAt: NOW - 8 * DAY }, now: NOW });
add("inviteBlock — quota du jour, dans le désordre", { op: "inviteBlock", history: { ...quiet, sentInLastDay: spread(10, NOW - 5 * HOUR, 1000).reverse() }, now: NOW });
add("inviteBlock — neuf envois", { op: "inviteBlock", history: { ...quiet, sentInLastDay: spread(9, NOW - 5 * HOUR, 1000) }, now: NOW });
add("inviteBlock — dix envois dont un de plus de 24 h", { op: "inviteBlock", history: { ...quiet, sentInLastDay: [NOW - DAY, ...spread(9, NOW - HOUR, 1000)] }, now: NOW });
add("inviteBlock — trop d'invitations en attente chez le destinataire", { op: "inviteBlock", history: { ...quiet, inviteePendingTotal: 10 }, now: NOW });
add("inviteBlock — neuf en attente chez le destinataire", { op: "inviteBlock", history: { ...quiet, inviteePendingTotal: 9 }, now: NOW });
add("guestQuotaBlock — aucun", { op: "guestQuotaBlock", created: [], now: NOW });
add("guestQuotaBlock — cinq", { op: "guestQuotaBlock", created: spread(5, NOW - HOUR, 1000), now: NOW });
add("guestQuotaBlock — six, dans le désordre", { op: "guestQuotaBlock", created: [NOW - 10, NOW - 5000, NOW - 20, NOW - 30, NOW - 40, NOW - 50], now: NOW });
add("guestQuotaBlock — six dont un périmé", { op: "guestQuotaBlock", created: [NOW - DAY - 1, ...spread(5, NOW - HOUR, 1000)], now: NOW });

const IDS = ["0f8fad5b-d9cb-469f-a165-70867728950e", "0F8FAD5BD9CB469FA16570867728950E", "7c9e6679-7425-40de-944b-e07fc1f90ae7", "", "abc", "é-É", "𝒜-b", "İd"];
for (const a of IDS.slice(0, 4)) for (const b of IDS.slice(0, 4)) add(`sameUserId — « ${a} » / « ${b} »`, { op: "sameUserId", a, b });
for (const userId of IDS) add(`defaultProfileColor — « ${userId} »`, { op: "defaultProfileColor", userId });
for (let index = 0; index < 24; index += 1) {
  add(`defaultProfileColor — identifiant ${index}`, { op: "defaultProfileColor", userId: `${(index * 2654435761).toString(16).padStart(8, "0")}-0000-4000-8000-${index.toString(16).padStart(12, "0")}` });
}
for (const value of ["violet", "red", "Violet", "purple", "", 3, null]) add(`isProfileColor — ${JSON.stringify(value)}`, { op: "isProfileColor", value });

for (const kind of ["owner", "member", "guest"] as const) {
  for (const families of [true, false]) {
    for (const guests of [true, false]) add(`isProfileKindAllowed — ${kind}, familles ${families}, invités ${guests}`, { op: "isProfileKindAllowed", kind, switches: { families, guests } });
  }
}
for (const count of [0, 1, 2, 6]) add(`isPickerRequired — ${count}`, { op: "isPickerRequired", count });

function run(input: Op): unknown {
  switch (input.op) {
    case "isValidPin": return isValidPin(input.value);
    case "pinGate": return pinGate(input.state, input.now);
    case "pinLockDuration": return pinLockDuration(input.lockCount);
    case "afterPinFailure": return afterPinFailure(input.state, input.now);
    case "capacityError": return capacityError(input.kind, input.counts);
    case "canAcceptInvitation": return canAcceptInvitation(input.counts);
    case "effectiveInvitationStatus": return effectiveInvitationStatus(input.invitation, input.now);
    case "inviteBlock": return inviteBlock(input.history, input.now);
    case "guestQuotaBlock": return guestQuotaBlock(input.created, input.now);
    case "sameUserId": return sameUserId(input.a, input.b);
    case "isProfileColor": return isProfileColor(input.value);
    case "defaultProfileColor": return defaultProfileColor(input.userId);
    case "isProfileKindAllowed": return isProfileKindAllowed(input.kind, input.switches);
    case "isPickerRequired": return isPickerRequired(input.count);
  }
}

describe("règles de la Famille — parité", () => {
  parityCases("family/rules.cases.json", INPUTS, run);
});
