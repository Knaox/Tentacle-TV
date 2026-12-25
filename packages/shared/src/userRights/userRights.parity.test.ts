/**
 * Parité des DROITS d'un compte (contrat, routes, validation d'un correctif)
 * avec le cœur Rust (`accounts/user_rights/`) — cas communs
 * `core/parity/accounts/userRights.cases.json`.
 *
 * Les clés refusées sont comparées TRIÉES : JavaScript les rend dans l'ordre
 * du corps reçu, le cœur dans l'ordre du contrat (un objet JSON n'y a pas d'ordre).
 * Les instants sont donnés en heure LOCALE (année, mois, jour, heure, minute,
 * seconde) : le résultat ne dépend pas du fuseau de la machine.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  ACCESS_SCHEDULE_DAYS, SYNC_PLAY_ACCESS, UNRATED_ITEM_TYPES, USER_RIGHTS_FIELDS, USER_RIGHTS_GROUPS, USER_RIGHTS_KEYS,
  USER_RIGHTS_REFUSALS, USER_RIGHTS_REFUSAL_STATUS, type AccessScheduleDto, type UserRightsOptions, type UserRightsPatch,
} from "./userRightsContract";
import {
  USER_RIGHTS_LIST_MAX, USER_RIGHTS_TAG_MAX, parseUserRightsPatch, patchAgainstOptions, schedulesAllowAt, selfLockoutKeys,
} from "./userRightsPatch";
import { USER_RIGHTS_ROUTES, userRightsPath, type UserRightsRouteName } from "./userRightsRoutes";

type Local = [number, number, number, number, number, number];
type Op =
  | { op: "catalog" }
  | { op: "path"; name: string; params: Record<string, string> }
  | { op: "parse"; body: unknown }
  | { op: "againstOptions"; patch: UserRightsPatch; options: UserRightsOptions }
  | { op: "allowAt"; schedules: AccessScheduleDto[]; local: Local }
  | { op: "selfLockout"; patch: UserRightsPatch; local: Local };

const LIB = "f137a2dd21bbc1b99aa5c0f6bf02a805";
const OTHER = "0a1b2c3d4e5f60718293a4b5c6d7e8f9";
const OPTIONS: UserRightsOptions = {
  libraries: [{ id: "F137A2DD-21BB-C1B9-9AA5-C0F6BF02A805", name: "Films", collectionType: "movies" }],
  parentalRatings: [{ name: "FR-10", score: 10, subScore: null }, { name: "FR-12", score: 12, subScore: 3 }],
  unratedItemTypes: ["Movie", "Series"],
  knownTags: [],
};
const NO_SUB: UserRightsOptions = { ...OPTIONS, parentalRatings: [{ name: "FR-10", score: 10, subScore: null }] };

const INPUTS: ParityInput<Op>[] = [];
const add = (name: string, input: Op) => INPUTS.push({ name, input });

add("le contrat", { op: "catalog" });
add("chemin : options", { op: "path", name: "options", params: {} });
add("chemin : lecture", { op: "path", name: "read", params: { userId: "abc" } });
add("chemin : paramètre encodé", { op: "path", name: "update", params: { userId: "a b/é?" } });
add("chemin : paramètre manquant", { op: "path", name: "read", params: {} });
add("chemin : paramètre vide", { op: "path", name: "read", params: { userId: "" } });

const BODIES: [string, unknown][] = [
  ["valide, mis en forme", {
    isDisabled: true, maxParentalRating: null, blockedTags: [" horreur ", "horreur"],
    enabledFolders: ["F137A2DD-21BB-C1B9-9AA5-C0F6BF02A805", LIB], syncPlayAccess: "JoinGroups",
    accessSchedules: [{ dayOfWeek: "Weekday", startHour: 8, endHour: 20.5 }],
  }],
  ["pas un objet : null", null], ["pas un objet : tableau", []], ["pas un objet : texte", "x"], ["vide", {}],
  ["clé inconnue", { isDisabled: true, isHidden: true }],
  ["clé du prototype", { toString: true }],
  ["booléen faux type", { isAdministrator: "true", enableRemoteAccess: 1 }],
  ["entier : bornes basses", { maxActiveSessions: -1, loginAttemptsBeforeLockout: -1 }],
  ["entier : bornes hautes", { maxActiveSessions: 1000, loginAttemptsBeforeLockout: 1001 }],
  ["entier : décimal", { maxActiveSessions: 1.5 }], ["entier : texte", { maxActiveSessions: "3" }],
  ["entier : null refusé", { maxActiveSessions: null }], ["entier : null permis", { maxParentalSubRating: null }],
  ["entier : très grand", { remoteClientBitrateLimit: 2147483648, maxParentalRating: 2147483647 }],
  ["entier : zéro", { remoteClientBitrateLimit: 0, maxParentalRating: 0 }],
  ["enum : inconnu", { syncPlayAccess: "Everything" }], ["enum : pas un texte", { syncPlayAccess: 1 }],
  ["étiquettes : vide après rognage", { blockedTags: ["ok", "   "] }],
  ["étiquettes : saut de ligne", { allowedTags: ["a\nb"] }],
  ["étiquettes : pas un texte", { allowedTags: ["a", 3] }],
  ["étiquettes : trop longue", { blockedTags: ["x".repeat(201)] }],
  ["étiquettes : 200 tout juste, doublons", { blockedTags: ["x".repeat(200), "a", "b", "a", " b "] }],
  ["étiquettes : pas une liste", { blockedTags: "horreur" }],
  ["étiquettes : trop nombreuses", { allowedTags: Array.from({ length: 501 }, (_, index) => `t${index}`) }],
  ["dossiers : identifiant faux", { enabledFolders: [LIB, "pas-un-guid"] }],
  ["dossiers : pas un texte", { enableContentDeletionFromFolders: [3] }],
  ["dossiers : vide", { enabledFolders: [] }],
  ["sans classification : connus, doublons", { blockUnratedItems: ["Movie", "Series", "Movie"] }],
  ["sans classification : inconnu", { blockUnratedItems: ["Movie", "Podcast"] }],
  ["plages : clé en trop", { accessSchedules: [{ dayOfWeek: "Monday", startHour: 1, endHour: 2, note: "x" }] }],
  ["plages : jour inconnu", { accessSchedules: [{ dayOfWeek: "Lundi", startHour: 1, endHour: 2 }] }],
  ["plages : heures à l'envers", { accessSchedules: [{ dayOfWeek: "Monday", startHour: 5, endHour: 5 }] }],
  ["plages : hors bornes", { accessSchedules: [{ dayOfWeek: "Monday", startHour: -1, endHour: 5 }, { dayOfWeek: "Sunday", startHour: 0, endHour: 24.5 }] }],
  ["plages : 0 à 24, vide", { accessSchedules: [{ dayOfWeek: "Everyday", startHour: 0, endHour: 24 }], blockedTags: [] }],
  ["plages : pas un objet", { accessSchedules: [null] }], ["plages : heure en texte", { accessSchedules: [{ dayOfWeek: "Monday", startHour: "1", endHour: 2 }] }],
  ["plusieurs refus", { isDisabled: "oui", maxActiveSessions: 5000, syncPlayAccess: "None", blockedTags: [""] }],
  ["tous les booléens", Object.fromEntries(USER_RIGHTS_KEYS.filter((key) => USER_RIGHTS_FIELDS[key].kind === "boolean").map((key) => [key, false]))],
];
for (const [name, body] of BODIES) add(`correctif : ${name}`, { op: "parse", body });

const AGAINST: [string, UserRightsPatch, UserRightsOptions][] = [
  ["tout existe", { enabledFolders: [LIB], maxParentalRating: 12, maxParentalSubRating: 3 }, OPTIONS],
  ["bibliothèque inconnue", { enabledFolders: [LIB, OTHER], enableContentDeletionFromFolders: [OTHER] }, OPTIONS],
  ["note hors table", { maxParentalRating: 16, isDisabled: true }, OPTIONS],
  ["note absente ou nulle", { maxParentalRating: null, maxParentalSubRating: null }, OPTIONS],
  ["sous-note hors table", { maxParentalSubRating: 4 }, OPTIONS],
  ["sous-note sans table", { maxParentalSubRating: 3 }, NO_SUB],
  ["listes vides", { enabledFolders: [], enableContentDeletionFromFolders: [] }, NO_SUB],
  ["rien à vérifier", { isDisabled: false, blockedTags: ["x"] }, OPTIONS],
];
for (const [name, patch, options] of AGAINST) add(`contre Jellyfin : ${name}`, { op: "againstOptions", patch, options });

const SCHEDULES: [string, AccessScheduleDto[]][] = [
  ["aucune", []],
  ["semaine 8-20,5", [{ dayOfWeek: "Weekday", startHour: 8, endHour: 20.5 }]],
  ["week-end 0-24", [{ dayOfWeek: "Weekend", startHour: 0, endHour: 24 }]],
  ["mercredi 14-18 et tous les jours 7-8", [{ dayOfWeek: "Wednesday", startHour: 14, endHour: 18 }, { dayOfWeek: "Everyday", startHour: 7, endHour: 8 }]],
];
// 2026-11-09 est un lundi ; novembre = mois 10.
const MOMENTS: Local[] = [
  [2026, 10, 9, 7, 59, 59], [2026, 10, 9, 8, 0, 0], [2026, 10, 9, 20, 30, 59], [2026, 10, 9, 20, 31, 0],
  [2026, 10, 11, 14, 0, 0], [2026, 10, 11, 18, 0, 30], [2026, 10, 11, 18, 1, 0], [2026, 10, 14, 0, 0, 0],
  [2026, 10, 15, 23, 59, 59], [2026, 10, 13, 7, 30, 0],
];
for (const [name, schedules] of SCHEDULES) {
  MOMENTS.forEach((local, index) => add(`plages ${name} — instant ${index}`, { op: "allowAt", schedules, local }));
}
const LOCKOUTS: [string, UserRightsPatch][] = [
  ["rien", { enableRemoteAccess: false }],
  ["se retirer l'administration", { isAdministrator: false }],
  ["la garder, se désactiver", { isAdministrator: true, isDisabled: true }],
  ["plages qui excluent maintenant", { accessSchedules: [{ dayOfWeek: "Weekend", startHour: 0, endHour: 24 }] }],
  ["plages qui permettent maintenant", { accessSchedules: [{ dayOfWeek: "Monday", startHour: 8, endHour: 9 }] }],
  ["plages vides", { accessSchedules: [], isDisabled: false }],
  ["tout à la fois", { isAdministrator: false, isDisabled: true, accessSchedules: [{ dayOfWeek: "Sunday", startHour: 1, endHour: 2 }] }],
];
for (const [name, patch] of LOCKOUTS) add(`soi-même : ${name}`, { op: "selfLockout", patch, local: [2026, 10, 9, 8, 30, 0] });

const dateOf = (local: Local) => new Date(local[0], local[1], local[2], local[3], local[4], local[5]);

function run(input: Op): unknown {
  switch (input.op) {
    case "catalog":
      return {
        fields: USER_RIGHTS_KEYS.map((key) => ({ key, ...USER_RIGHTS_FIELDS[key] })),
        groups: USER_RIGHTS_GROUPS,
        scheduleDays: ACCESS_SCHEDULE_DAYS,
        unratedItemTypes: UNRATED_ITEM_TYPES,
        syncPlayAccess: SYNC_PLAY_ACCESS,
        refusals: USER_RIGHTS_REFUSALS.map((code) => ({ code, status: USER_RIGHTS_REFUSAL_STATUS[code] })),
        listMax: USER_RIGHTS_LIST_MAX,
        tagMax: USER_RIGHTS_TAG_MAX,
        routes: Object.entries(USER_RIGHTS_ROUTES).map(([name, spec]) => ({ name, ...spec })),
      };
    case "path":
      try {
        return { path: userRightsPath(input.name as UserRightsRouteName, input.params) };
      } catch {
        return { path: null };
      }
    case "parse": {
      const parsed = parseUserRightsPatch(input.body);
      return parsed.ok ? parsed : { ok: false, fields: [...parsed.fields].sort() };
    }
    case "againstOptions":
      return patchAgainstOptions(input.patch, input.options).sort();
    case "allowAt":
      return schedulesAllowAt(input.schedules, dateOf(input.local));
    case "selfLockout":
      return selfLockoutKeys(input.patch, dateOf(input.local)).sort();
  }
}

describe("accounts/userRights", () => {
  parityCases<Op, unknown>("accounts/userRights.cases.json", INPUTS, run);
});
