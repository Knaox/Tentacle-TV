/**
 * Parité de ce que Réglages › Famille OFFRE (`familyClient`, gestes,
 * « Reproposer », rôles, édition simple, résumé des droits, couleur du visage)
 * avec le cœur Rust (`core/crates/tentacle-core/src/family/client/`,
 * `prompts_reset.rs`) — cas communs `core/parity/family/client.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { ServerCapability } from "../serverCapabilities/serverCapabilities";
import {
  candidateView, familyActions, familyCounts, familyOwnerName, familyPosterRequestOf, familyViewerRole, guestCanRequest, isOwnProfile,
  mayGrantGuestRequests, ownedCounts, ownerActions, pickPosterInvitation, profileActions, profileColorStops, sessionManages,
} from "./familyClient";
import type {
  FamilyAccountDto, FamilyCapability, FamilyDto, FamilyOverviewDto, FamilyProfileColor, FamilyProfileDto, FamilySwitches, IncomingInvitationDto,
} from "./familyContract";
import { faceColorOf } from "./familyFaceColor";
import { answerableInvitations, familyEntryShown, familyGestureExists, familyGrowth } from "./familyGestures";
import type { FamilyLibrariesDto } from "./familyLibraries";
import type { GuestParentalControls } from "./familyParental";
import type { PickerProfilesDto } from "./familyPickerContract";
import { promptsResetOffer } from "./familyPromptsOffer";
import { PROMPTS_RESET_SEEN_KEY, honorPromptsReset, parsePromptsResetSeen, promptsResetDue, promptsResetPending, withPromptsResetSeen } from "./familyPromptsReset";
import { FAMILY_ERROR_STATUS, type FamilyErrorCode } from "./familyProtocol";
import { familyRightsOf } from "./familyRights";
import { effectiveMaxRating, familyRightsSummary } from "./familyRightsSummary";
import { hasParentalControl, isFamilyParent, profileRoleActions } from "./familyRolesClient";
import { editedSummaryKinds, familySimpleEditing } from "./familySimpleEditing";

type Feature = Pick<FamilyCapability, "guests" | "guestRequests">;
type Op =
  | { op: "overview"; overview: FamilyOverviewDto; viewerUserId: string | null; guestRequests?: boolean; capabilities: string[]; now: number }
  | { op: "noOverview"; now: number }
  | { op: "gesture"; code: string | null }
  | { op: "summary"; profile: FamilyProfileDto; libraries?: FamilyLibrariesDto | null; family?: Feature }
  | { op: "maxRating"; wanted: number | null; ceiling: number | null }
  | { op: "poster"; incoming: IncomingInvitationDto[]; dismissed: string[]; requestedId: string | null; now: number }
  | { op: "posterRequest"; type: string; refId?: string | null }
  | { op: "candidate"; status?: string | null }
  | { op: "faceColor"; activeColor: string | null; listing?: object | null; overview?: object | null; accountId: string | null }
  | { op: "colorStops"; color: string }
  | { op: "promptsReset"; stored: string | null; userId: string | null; resetAt: string | null };

const NOW = Date.parse("2026-11-12T15:00:00.000Z");
const INPUTS: ParityInput<Op>[] = [];
const add = (name: string, input: Op) => INPUTS.push({ name, input });
const OWNER = "0f8fad5b-d9cb-469f-a165-70867728950e";
const MEMBER = "7c9e6679-7425-40de-944b-e07fc1f90ae7";
const PARENT = "3f2504e0-4f89-41d3-9a0c-0305e82c3301";
const NONE: GuestParentalControls = { maxParentalRating: null, maxParentalSubRating: null, blockUnratedItems: [], blockedTags: [], accessSchedules: [] };
const STRICT: GuestParentalControls = { ...NONE, maxParentalRating: 12, blockUnratedItems: ["Movie"], blockedTags: ["gore", "Gore"], accessSchedules: [{ dayOfWeek: "Everyday", startHour: 8, endHour: 20 }] };

// Seuls les champs que ces règles lisent : les cas communs restent légers.
const profile = (userId: string, kind: FamilyProfileDto["kind"], more: Partial<FamilyProfileDto> = {}) =>
  ({ userId, kind, color: "teal", hasPin: false, imageTag: null, createdBy: null, rights: null, ...more }) as FamilyProfileDto;
const PROFILES: FamilyProfileDto[] = [
  profile(OWNER, "owner", { hasPin: true, imageTag: "photo", color: "violet" }),
  profile(MEMBER, "member", { rights: { createGuests: true }, parental: NONE, parentalCeiling: { ...NONE, allowedTags: [] }, color: "pink" }),
  profile(PARENT, "member", { rights: { createGuests: false }, parent: true, hasPin: true, imageTag: "x", parental: STRICT }),
  profile("mineur", "member", { rights: { createGuests: false }, parental: STRICT, parentalCeiling: { ...NONE, maxParentalRating: 10, blockedTags: ["peur"], allowedTags: [] } }),
  profile("invite-du-proprio", "guest", { createdBy: OWNER, guestRights: { requestTitles: true }, parental: null, imageTag: "y" }),
  profile("invite-du-membre", "guest", { createdBy: MEMBER.toUpperCase(), guestRights: { requestTitles: false, suspended: true }, parental: STRICT }),
  profile("invite-ancien", "guest", { createdBy: null }),
];
const SWITCHES: FamilySwitches[] = [{ families: true, guests: true }, { families: true, guests: false }, { families: false, guests: true }];
const account = (more: Partial<FamilyAccountDto> = {}): FamilyAccountDto => ({ canOwn: true, canJoin: false, reviewAccount: false, hasPin: false, personalSession: true, ...more });
const ACCOUNTS: FamilyAccountDto[] = [
  account(), account({ personalSession: false }), account({ personalSession: false, managing: true }), account({ reviewAccount: true }), account({ canOwn: false }),
  account({ creation: { createFamily: false, createGuests: true } }), account({ creation: { createFamily: true, createGuests: false, grantGuestRequests: false } }),
  account({ creation: { createFamily: true, createGuests: true, grantGuestRequests: true } }),
];
const invitation = (id: string, expiresAt: string, snoozedUntil: string | null, createdAt = "2026-11-10T10:00:00.000Z"): IncomingInvitationDto => ({
  id, familyId: "f", ownerUserId: OWNER, ownerName: "Damien", createdAt, expiresAt, snoozedUntil,
});
const INCOMING = [
  invitation("expiree", "2026-11-12T14:00:00.000Z", null), invitation("valable", "2026-11-19T10:00:00.000Z", null, "2026-11-11T10:00:00.000Z"),
  invitation("plus-tard", "2026-11-19T10:00:00.000Z", "2026-11-13T10:00:00.000Z", "2026-11-09T10:00:00.000Z"),
  invitation("reveillee", "2026-11-19T10:00:00.000Z", "2026-11-12T10:00:00.000Z", "2026-11-11T09:00:00.000Z"), invitation("illisible", "bientôt", null, "x"),
];
const familyOf = (role: "owner" | "member", viewerParent: boolean, switches: FamilySwitches, profiles: FamilyProfileDto[], pending: number, creation: FamilyAccountDto["creation"]): FamilyDto => ({
  id: "f", role, ...(viewerParent && { parent: true }), owner: { userId: OWNER, name: "Damien" }, profiles,
  pendingInvitations: Array.from({ length: pending }, (_, index) => ({ id: `p${index}` })) as FamilyDto["pendingInvitations"],
  rights: familyRightsOf(role, role === "member" ? { createGuests: true } : null, switches, { parent: viewerParent, ...(creation && { creation }) }),
  createdAt: "2026-01-01T00:00:00.000Z", since: null,
});
const CAPABILITIES = [[], ["family.parentalControls", "family.memberParental", "family.libraryLimits"], ["family.parentalControls"]];

let count = 0;
const pick = (...indexes: number[]) => indexes.map((index) => PROFILES[index]);
for (const switches of SWITCHES) {
  ACCOUNTS.forEach((acc, a) => {
    // Tous les comptes sous les interrupteurs allumés ; les autres réglages sur deux comptes.
    if (switches !== SWITCHES[0] && a !== 0 && a !== 2) return;
    const shapes: [string, FamilyDto | null, string | null][] = [
      ["aucune famille", null, OWNER],
      ["propriétaire", familyOf("owner", false, switches, a === 0 ? PROFILES : pick(0, 1, 3, 4), a % 2, acc.creation), OWNER],
      ["membre", familyOf("member", false, switches, pick(0, 1, 5, 6), 0, acc.creation), MEMBER],
      ["parent", familyOf("member", true, switches, pick(0, 2, 3, 5), 0, acc.creation), PARENT.toUpperCase()],
      ["famille pleine", familyOf("owner", false, switches, pick(0, 1, 2, 4, 5), 1, acc.creation), OWNER],
    ];
    // Le premier compte éprouve les cinq formes ; les autres, trois.
    for (const [label, family, viewer] of a === 0 && switches === SWITCHES[0] ? shapes : [shapes[0], shapes[1], shapes[a % 2 === 0 ? 3 : 2]]) {
      // Un cas sur deux garde la forme v1 et des invitations : les cas communs restent légers.
      count += 1;
      const overview: FamilyOverviewDto = {
        v: 2, switches, account: acc, family,
        owned: count % 2 === 0 && family ? { id: "f", profiles: family.profiles.map(({ userId, kind }) => ({ userId, kind }) as FamilyProfileDto), pendingInvitations: family.pendingInvitations, createdAt: "" } : null,
        memberships: [], incoming: family ? [] : count % 3 === 0 ? INCOMING : INCOMING.slice(0, count % 3), limits: { maxProfiles: 6, maxGuests: 3 },
      };
      const viewerUserId = count % 7 === 0 ? null : viewer;
      add(`vue d'ensemble — ${label}, cas ${count}`, { op: "overview", overview, viewerUserId, ...(count % 4 !== 0 && { guestRequests: count % 4 === 1 }), capabilities: CAPABILITIES[count % 3], now: NOW });
    }
  });
}
add("aucune vue d'ensemble", { op: "noOverview", now: NOW });
for (const code of [null, ...Object.keys(FAMILY_ERROR_STATUS)]) add(`geste — ${code}`, { op: "gesture", code });

const LIBRARIES: (FamilyLibrariesDto | null | undefined)[] = [
  undefined, null, { available: [], allowed: null },
  { available: [{ id: "AA-11", name: "Films", collectionType: "movies" }, { id: "bb22", name: "Séries", collectionType: "tvshows" }], allowed: ["aa11"] },
  { available: [{ id: "AA-11", name: "Films", collectionType: "movies" }, { id: "bb22", name: "Séries", collectionType: "tvshows" }], allowed: ["BB-22", "aa11", "autre"] },
  { available: [{ id: "AA-11", name: "Films", collectionType: null }], allowed: [] },
];
const FEATURES: (Feature | undefined)[] = [undefined, { guests: true, guestRequests: true }, { guests: false }];
PROFILES.forEach((subject, p) => LIBRARIES.forEach((libraries, l) => {
  const family = FEATURES[(p + l) % FEATURES.length];
  add(`résumé des droits — profil ${p}, bibliothèques ${l}`, { op: "summary", profile: subject, ...(libraries !== undefined && { libraries }), ...(family && { family }) });
}));
for (const [wanted, ceiling] of [[null, null], [12, null], [null, 10], [12, 10], [0, 16], [16, 16]] as const) add(`note effective — ${wanted} / ${ceiling}`, { op: "maxRating", wanted, ceiling });

for (const requestedId of [null, "", "valable", "expiree", "plus-tard", "inconnue"]) {
  for (const dismissed of [[], ["reveillee"], ["reveillee", "illisible", "valable"]]) add(`affiche — demandée ${JSON.stringify(requestedId)}, fermées ${dismissed.length}`, { op: "poster", incoming: INCOMING, dismissed, requestedId, now: NOW });
}
add("affiche — aucune invitation", { op: "poster", incoming: [], dismissed: [], requestedId: null, now: NOW });
for (const [type, refId] of [["family_invite", "abc"], ["family_invite", null], ["family_invite", ""], ["family_dissolved", "abc"], ["family_invite", undefined]] as const) add(`cloche — ${type}, ${JSON.stringify(refId)}`, { op: "posterRequest", type, ...(refId !== undefined && { refId }) });
for (const status of [undefined, null, "available", "in_family", "invited", "autre"]) add(`candidat — ${JSON.stringify(status)}`, { op: "candidate", ...(status !== undefined && { status }) });
for (const color of ["violet", "pink", "blue", "teal", "green", "amber", "orange", "red", "inconnue"]) add(`dégradé — ${color}`, { op: "colorStops", color });

const listing = (pickerRequired: boolean, personalColor: string | null) => ({ pickerRequired, profiles: [{ userId: "a", personal: false, color: "red" }, ...(personalColor ? [{ userId: OWNER, personal: true, color: personalColor }] : [])] });
const family2 = { family: { profiles: [{ userId: OWNER.toUpperCase(), color: "amber" }, { userId: MEMBER, color: "green" }] } };
for (const activeColor of [null, "", "blue"]) {
  for (const [l, lst] of [[0, undefined], [1, null], [2, listing(true, "pink")], [3, listing(false, "pink")], [4, listing(true, null)]] as const) {
    for (const [o, ovw] of [[0, undefined], [1, family2], [2, { family: { profiles: family2.family.profiles.slice(0, 1) } }], [3, { family: null }]] as const) {
      for (const accountId of (l + o) % 2 === 0 ? [OWNER] : [null, "ailleurs"]) add(`couleur du visage — ${JSON.stringify(activeColor)}, liste ${l}, vue ${o}, compte ${accountId}`, { op: "faceColor", activeColor, ...(lst !== undefined && { listing: lst }), ...(ovw !== undefined && { overview: ovw }), accountId });
    }
  }
}
const SEEN = [null, "", "x", "[]", JSON.stringify({ lea: "2026-11-10T10:00:00.000Z", tom: "pas une date", "": "x", "5": "2026-11-01T00:00:00.000Z", zoe: 3 })];
for (const stored of SEEN) {
  for (const userId of [null, "", "lea", "tom", "nouveau"]) {
    for (const resetAt of userId === "lea" ? [null, "", "2026-11-10T10:00:00.000Z", "2026-11-11T10:00:00.000Z", "illisible"] : [null, "2026-11-11T10:00:00.000Z"]) add(`reproposer — mémoire ${SEEN.indexOf(stored)}, ${JSON.stringify(userId)}, ${JSON.stringify(resetAt)}`, { op: "promptsReset", stored, userId, resetAt });
  }
}
add("reproposer — vingt profils retenus au plus", { op: "promptsReset", stored: JSON.stringify(Object.fromEntries(Array.from({ length: 25 }, (_, index) => [`profil-${index}`, "2026-11-01T00:00:00.000Z"]))), userId: "nouveau", resetAt: "2026-11-12T00:00:00.000Z" });

function run(input: Op): unknown {
  switch (input.op) {
    case "overview": {
      const { overview, viewerUserId } = input;
      const capability = input.guestRequests === undefined ? {} : { guestRequests: input.guestRequests };
      const capabilities = new Set(input.capabilities) as ReadonlySet<ServerCapability>;
      return {
        manages: sessionManages(overview.account), actions: familyActions(overview), ownerActions: ownerActions(overview), counts: familyCounts(overview.family), ownedCounts: ownedCounts(overview.owned),
        viewerRole: familyViewerRole(overview), ownerName: familyOwnerName(overview), growth: familyGrowth(overview), entryShown: familyEntryShown(overview, input.now),
        answerable: answerableInvitations(overview).map((entry) => entry.id), mayGrant: mayGrantGuestRequests(overview, capability),
        profiles: (overview.family?.profiles ?? []).map((subject) => {
          const editing = familySimpleEditing(overview, subject, viewerUserId, capabilities, capability);
          return {
            own: isOwnProfile(subject, viewerUserId), parent: isFamilyParent(subject), restricted: hasParentalControl(subject), canRequest: guestCanRequest(subject),
            actions: profileActions(overview, subject, viewerUserId, capability), roles: profileRoleActions(overview, subject, viewerUserId),
            offer: promptsResetOffer(overview, subject, viewerUserId), editing, kinds: editedSummaryKinds(editing),
          };
        }),
      };
    }
    case "noOverview": return { shown: familyEntryShown(null, input.now), answerable: answerableInvitations(null).length };
    case "gesture": return familyGestureExists(input.code as FamilyErrorCode | null);
    case "summary": return familyRightsSummary({ profile: input.profile, libraries: input.libraries, family: input.family });
    case "maxRating": return effectiveMaxRating({ maxParentalRating: input.wanted }, { maxParentalRating: input.ceiling });
    case "poster": return pickPosterInvitation(input.incoming, { now: input.now, dismissed: new Set(input.dismissed), requestedId: input.requestedId })?.id ?? null;
    case "posterRequest": return familyPosterRequestOf({ type: input.type, refId: input.refId });
    case "candidate": return candidateView({ status: input.status as never });
    case "faceColor": return faceColorOf({
      activeColor: input.activeColor as FamilyProfileColor | null, listing: input.listing as Pick<PickerProfilesDto, "pickerRequired" | "profiles"> | null | undefined,
      overview: input.overview as Pick<FamilyOverviewDto, "family"> | null | undefined, accountId: input.accountId,
    }) ?? null;
    case "colorStops": return profileColorStops(input.color as FamilyProfileColor);
    case "promptsReset": {
      const seen = parsePromptsResetSeen(input.stored);
      const kept = new Map<string, string>(input.stored === null ? [] : [[PROMPTS_RESET_SEEN_KEY, input.stored]]);
      let written: string | null = null;
      const pending = promptsResetPending({ getItem: (key) => kept.get(key) ?? null }, input.userId, input.resetAt);
      const due = honorPromptsReset({ getItem: (key) => kept.get(key) ?? null, setItem: (_key, value) => { written = value; } }, input.userId, input.resetAt, () => undefined);
      return {
        seen: Object.entries(seen), due: promptsResetDue(input.resetAt, input.userId ? seen[input.userId] : undefined), pending, honored: { due, stored: written },
        with: Object.entries(withPromptsResetSeen(seen, input.userId ?? "x", input.resetAt ?? "y")),
      };
    }
  }
}

describe("ce que Réglages › Famille offre — parité", () => {
  parityCases("family/client.cases.json", INPUTS, run);
});
