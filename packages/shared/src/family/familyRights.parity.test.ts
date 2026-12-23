/**
 * Parité des DROITS de la Famille (droits du rôle, gestion depuis un profil,
 * droits de création) avec le cœur Rust (`family/rights.rs`, `callers.rs`,
 * `roles.rs`) — cas communs `core/parity/family/rights.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { profileManage, rightsReachSomething } from "./familyCallers";
import type { FamilyCreationAllowed, FamilyMemberRights, FamilyRights, FamilyRole, FamilySwitches } from "./familyContract";
import { canManageGuest, canResetPrompts, familyRightsOf, type FamilyRightsContext, type PromptsResetTarget } from "./familyRights";
import {
  creationRightValue, guestRequestState, isRestrictableMember, resolveFamilyCreation,
  type FamilyCreationDefaults, type FamilyCreationRights, type FamilyCreationRightValue,
} from "./familyRoles";

type Op =
  | { op: "familyRightsOf"; role: FamilyRole | null; memberRights: FamilyMemberRights | null; switches: FamilySwitches; context?: FamilyRightsContext }
  | { op: "canManageGuest"; rights: FamilyRights; createdBy: string | null; actor: string }
  | { op: "canResetPrompts"; rights: FamilyRights; target: PromptsResetTarget; actor: string }
  | { op: "rightsReachSomething"; rights: FamilyRights; ownGuests: number }
  | { op: "profileManage"; rights: FamilyRights | null; hasPin: boolean; ownGuests: number }
  | { op: "resolveFamilyCreation"; input: Parameters<typeof resolveFamilyCreation>[0] }
  | { op: "guestRequestState"; stored: boolean; granterAllowed: boolean }
  | { op: "creationRightValue"; value?: unknown }
  | { op: "isRestrictableMember"; profile: { kind: string; parent?: boolean }; isAdministrator: boolean | null };

const INPUTS: ParityInput<Op>[] = [];
const add = (name: string, input: Op) => INPUTS.push({ name, input });
const BOOLS = [true, false];
const OWNER = "0f8fad5b-d9cb-469f-a165-70867728950e";
const MEMBER = "7c9e6679-7425-40de-944b-e07fc1f90ae7";
const GUEST = "3f2504e0-4f89-41d3-9a0c-0305e82c3301";

const SWITCHES: FamilySwitches[] = [
  { families: true, guests: true },
  { families: true, guests: false },
  { families: false, guests: true },
  { families: true, guests: true, guestRequests: true },
];
const CREATIONS: (FamilyCreationAllowed | undefined)[] = [
  undefined,
  { createFamily: true, createGuests: true },
  { createFamily: true, createGuests: false, grantGuestRequests: true },
];
const RIGHTS: FamilyRights[] = [];
for (const role of ["owner", "member", null] as const) {
  for (const memberRights of [null, { createGuests: true }]) {
    for (const switches of SWITCHES) {
      for (const parent of [undefined, true, false]) {
        for (const creation of CREATIONS) {
          const context: FamilyRightsContext = { ...(parent !== undefined && { parent }), ...(creation && { creation }) };
          add(`familyRightsOf — cas ${INPUTS.length}`, { op: "familyRightsOf", role, memberRights, switches, context });
          const rights = familyRightsOf(role, memberRights, switches, context);
          if (!RIGHTS.some((known) => JSON.stringify(known) === JSON.stringify(rights))) RIGHTS.push(rights);
        }
      }
    }
  }
}
add("familyRightsOf — sans contexte", { op: "familyRightsOf", role: "member", memberRights: { createGuests: true }, switches: SWITCHES[0] });
// Des droits d'un serveur d'avant la 1.30.0 : ni rôles ni mineurs.
RIGHTS.push({ manageMembers: true, createGuests: true, manageGuests: "all" }, { manageMembers: false, createGuests: false, manageGuests: "own" });

RIGHTS.forEach((rights, index) => {
  for (const createdBy of [null, MEMBER, MEMBER.toUpperCase().replace(/-/g, ""), OWNER]) {
    add(`canManageGuest — droits ${index}, créé par ${createdBy}`, { op: "canManageGuest", rights, createdBy, actor: MEMBER });
  }
  for (const ownGuests of [0, 1]) {
    add(`rightsReachSomething — droits ${index}, ${ownGuests} invité`, { op: "rightsReachSomething", rights, ownGuests });
    for (const hasPin of BOOLS) add(`profileManage — droits ${index}, code ${hasPin}, ${ownGuests} invité`, { op: "profileManage", rights, hasPin, ownGuests });
  }
  const targets: PromptsResetTarget[] = [
    { userId: MEMBER.toUpperCase(), kind: "member", createdBy: null },
    { userId: MEMBER, kind: "guest", createdBy: null },
    { userId: OWNER, kind: "owner", createdBy: null },
    { userId: GUEST, kind: "guest", createdBy: MEMBER },
    { userId: GUEST, kind: "guest", createdBy: OWNER },
    { userId: GUEST, kind: "member", createdBy: null },
    { userId: GUEST, kind: "member", parent: true, createdBy: null },
    { userId: GUEST, kind: "member", parent: false, createdBy: null },
  ];
  targets.forEach((target, at) => add(`canResetPrompts — droits ${index}, cible ${at}`, { op: "canResetPrompts", rights, target, actor: MEMBER }));
});
for (const hasPin of BOOLS) add(`profileManage — aucun droit, code ${hasPin}`, { op: "profileManage", rights: null, hasPin, ownGuests: 3 });

const VALUES: FamilyCreationRightValue[] = ["inherit", "allow", "deny"];
const RIGHT_SETS: FamilyCreationRights[] = [
  ...VALUES.map((value) => ({ createFamily: value, createGuests: value, grantGuestRequests: value })),
  { createFamily: "allow", createGuests: "deny" },
  { createFamily: "inherit", createGuests: "allow", grantGuestRequests: "deny" },
];
const DEFAULTS: FamilyCreationDefaults[] = [
  { createFamily: false, createGuests: false },
  { createFamily: true, createGuests: true, grantGuestRequests: true },
];
for (const rights of RIGHT_SETS) {
  for (const defaults of DEFAULTS) {
    for (const switches of SWITCHES) {
      for (const isAdministrator of BOOLS) {
        for (const requestExtension of [undefined, true]) {
          const input = { rights, defaults, switches, isAdministrator, ...(requestExtension !== undefined && { requestExtension }) };
          add(`resolveFamilyCreation — cas ${INPUTS.length}`, { op: "resolveFamilyCreation", input });
        }
      }
    }
  }
}
for (const stored of BOOLS) for (const granterAllowed of BOOLS) add(`guestRequestState — ${stored}, ${granterAllowed}`, { op: "guestRequestState", stored, granterAllowed });
for (const value of ["inherit", "allow", "deny", "Allow", "", 1, null, true]) add(`creationRightValue — ${JSON.stringify(value)}`, { op: "creationRightValue", value });
for (const kind of ["owner", "member", "guest", "other"]) {
  for (const parent of [undefined, true, false]) {
    for (const isAdministrator of [true, false, null]) {
      add(`isRestrictableMember — ${kind}, parent ${parent}, admin ${isAdministrator}`, { op: "isRestrictableMember", profile: { kind, ...(parent !== undefined && { parent }) }, isAdministrator });
    }
  }
}

function run(input: Op): unknown {
  switch (input.op) {
    case "familyRightsOf": return familyRightsOf(input.role, input.memberRights, input.switches, input.context);
    case "canManageGuest": return canManageGuest(input.rights, input.createdBy, input.actor);
    case "canResetPrompts": return canResetPrompts(input.rights, input.target, input.actor);
    case "rightsReachSomething": return rightsReachSomething(input.rights, input.ownGuests);
    case "profileManage": return profileManage(input.rights, input.hasPin, input.ownGuests);
    case "resolveFamilyCreation": return resolveFamilyCreation(input.input);
    case "guestRequestState": return guestRequestState(input.stored, input.granterAllowed);
    case "creationRightValue": return creationRightValue(input.value);
    case "isRestrictableMember": return isRestrictableMember(input.profile, input.isAdministrator);
  }
}

describe("droits de la Famille — parité", () => {
  parityCases("family/rights.cases.json", INPUTS, run);
});
