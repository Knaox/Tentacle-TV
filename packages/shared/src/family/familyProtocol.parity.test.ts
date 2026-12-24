/**
 * Parité du PROTOCOLE de la Famille (table des refus, lecture d'un refus, ce
 * que l'écran en fait) avec le cœur Rust (`family/protocol.rs`,
 * `profile_refusal.rs`) — cas communs `core/parity/family/protocol.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { familyErrorKey, familyErrorOf, familyNotificationKey, isFamilyErrorCode, isFamilyNotificationType, isProfileEndedReply } from "./familyLabels";
import { profileRefusalOf, refusalReloadsProfiles } from "./familyProfileRefusal";
import {
  FAMILY_ERROR_STATUS, FAMILY_NOTIFICATION_TYPES, FAMILY_PROFILE_ENDED_CLOSE_CODE, FAMILY_PUSH_PREF_KEY,
  type FamilyErrorCode, type FamilyNotificationType,
} from "./familyProtocol";

type Op =
  | { op: "errorTable" }
  | { op: "constants" }
  | { op: "isFamilyErrorCode"; value?: unknown }
  | { op: "familyErrorOf"; source?: unknown }
  | { op: "isProfileEndedReply"; source?: unknown }
  | { op: "familyErrorKey"; code: string }
  | { op: "notification"; type: string }
  | { op: "profileRefusalOf"; status: number; body?: unknown };

const INPUTS: ParityInput<Op>[] = [];
const add = (name: string, input: Op) => INPUTS.push({ name, input });
const CODES = Object.keys(FAMILY_ERROR_STATUS) as FamilyErrorCode[];

add("la table des refus, dans l'ordre du contrat", { op: "errorTable" });
add("les constantes du protocole", { op: "constants" });
for (const value of [...CODES.slice(0, 3), "family.unknown", "toString", "constructor", "", 3, null]) add(`isFamilyErrorCode — ${JSON.stringify(value)}`, { op: "isFamilyErrorCode", value });
for (const code of CODES) add(`familyErrorKey — ${code}`, { op: "familyErrorKey", code });
for (const type of [...FAMILY_NOTIFICATION_TYPES, "family_other", ""]) add(`notification — « ${type} »`, { op: "notification", type });

const BODIES: unknown[] = [
  ...CODES.map((code) => ({ code, message: "refus" })),
  { code: "family.pin_invalid", message: "Code faux", attemptsLeft: 2 },
  { code: "family.pin_invalid", message: "Code faux", attemptsLeft: -1 },
  { code: "family.pin_invalid", attemptsLeft: "2" },
  { code: "family.pin_locked", message: "Bloqué", lockedUntil: "2026-11-12T16:00:00.000Z" },
  { code: "family.pin_locked", lockedUntil: 12 },
  { code: "family.invite_closed", message: "x", status: "accepted", retryAt: "2026-11-13T00:00:00.000Z" },
  { code: "family.pairing_required", message: "x", revoked: true },
  { code: "family.pairing_required", message: "x", revoked: "true" },
  JSON.stringify({ code: "family.pin_invalid", message: "texte brut", attemptsLeft: 4 }),
  JSON.stringify({ code: "family.pairing_required", revoked: true }),
  "pas du json",
  "",
  '{"code":"family.disabled"',
  { message: "Session terminée", revoked: true, profileEnded: true },
  JSON.stringify({ message: "Session terminée", revoked: true, profileEnded: true }),
  { revoked: true },
  JSON.stringify({ revoked: true }),
  { profileEnded: "true" },
  { error: "unauthorized" },
  { code: "other.code", message: "ailleurs" },
  { code: 42 },
  ["family.disabled"],
  null,
  42,
  true,
  "null",
  "[]",
];
BODIES.forEach((source, index) => {
  add(`familyErrorOf — corps ${index}`, { op: "familyErrorOf", source });
  add(`isProfileEndedReply — corps ${index}`, { op: "isProfileEndedReply", source });
  for (const status of index < CODES.length ? [FAMILY_ERROR_STATUS[CODES[index]]] : [0, 400, 401, 403, 408, 429, 500, 503]) {
    add(`profileRefusalOf — ${status}, corps ${index}`, { op: "profileRefusalOf", status, body: source });
  }
});

function run(input: Op): unknown {
  switch (input.op) {
    case "errorTable": return Object.entries(FAMILY_ERROR_STATUS);
    case "constants": return { notificationTypes: FAMILY_NOTIFICATION_TYPES, closeCode: FAMILY_PROFILE_ENDED_CLOSE_CODE, pushPrefKey: FAMILY_PUSH_PREF_KEY };
    case "isFamilyErrorCode": return isFamilyErrorCode(input.value);
    case "familyErrorOf": return familyErrorOf(input.source);
    case "isProfileEndedReply": return isProfileEndedReply(input.source);
    case "familyErrorKey": return familyErrorKey(input.code as FamilyErrorCode);
    case "notification": return { known: isFamilyNotificationType(input.type), key: familyNotificationKey(input.type as FamilyNotificationType) };
    case "profileRefusalOf": {
      const refusal = profileRefusalOf(input.status, input.body);
      return { refusal, reloads: refusalReloadsProfiles(refusal) };
    }
  }
}

describe("protocole de la Famille — parité", () => {
  parityCases("family/protocol.cases.json", INPUTS, run);
});
