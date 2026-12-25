/**
 * Parité du contrôle parental SIMPLIFIÉ (paliers d'âge, bibliothèques) et du
 * rappel du code PIN avec le cœur Rust (`family/parental_age.rs`,
 * `parental_libraries.rs`, `pin_reminder.rs`) — cas communs
 * `core/parity/family/parentalSimple.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { FamilyParentalOptionsDto, GuestParentalControls } from "./familyParental";
import {
  PARENTAL_AGE_TIERS, cappedByCeiling, currentCappedByCeiling, currentParentalAge, parentalAgeChoices, parentalAgeKey,
  parentalAgeSlots, parentalRatingNames, withParentalAge,
} from "./familyParentalAge";
import { parentalLibrariesCount, parentalLibraryRows, toggleParentalLibrary, type ParentalLibraryOption } from "./familyParentalLibraries";
import { FAMILY_PIN_HINT, familyPinReminder, type FamilyPinReminderInput } from "./familyPinReminder";

type Ratings = FamilyParentalOptionsDto["parentalRatings"];
type Op =
  | { op: "tiers" }
  | { op: "age"; ratings: Ratings; controls: GuestParentalControls; ceiling: number | null | "none" }
  | { op: "set"; ratings: Ratings; controls: GuestParentalControls }
  | { op: "names"; ratings: Ratings; score: number; subScore: number | null }
  | { op: "libraries"; available: ParentalLibraryOption[]; allowed: string[] | null; toggle: string }
  | { op: "pinReminder"; input: FamilyPinReminderInput };

const INPUTS: ParityInput<Op>[] = [{ name: "les paliers", input: { op: "tiers" } }];
const add = (name: string, input: Op) => INPUTS.push({ name, input });

const FR: Ratings = [
  { name: "Tous publics", score: 0, subScore: null }, { name: "U", score: 0, subScore: null }, { name: "10", score: 10, subScore: null },
  { name: "12", score: 12, subScore: null }, { name: "16", score: 16, subScore: null }, { name: "18", score: 18, subScore: null },
];
const US: Ratings = [
  { name: "G", score: 0, subScore: 0 }, { name: "TV-Y", score: 0, subScore: 0 }, { name: "TV-Y7", score: 7, subScore: 0 }, { name: "PG", score: 10, subScore: 0 },
  { name: "TV-PG", score: 10, subScore: 0 }, { name: "PG-13", score: 13, subScore: 0 }, { name: "TV-14", score: 14, subScore: 0 },
  { name: "R", score: 17, subScore: 0 }, { name: "TV-MA", score: 17, subScore: 1 }, { name: "NC-17", score: 17, subScore: 2 }, { name: "R", score: 17, subScore: 1 },
];
const TABLES: Ratings[] = [FR, US, [], [{ name: "Adultes", score: 18, subScore: null }], [{ name: "6+", score: 6, subScore: null }, { name: "6", score: 6, subScore: 3 }, { name: "Tous", score: 3, subScore: null }]];
const NONE: GuestParentalControls = { maxParentalRating: null, maxParentalSubRating: null, blockUnratedItems: [], blockedTags: [], accessSchedules: [] };
const RATED: [number | null, number | null][] = [[null, null], [null, 2], [0, null], [6, null], [6, 3], [6, 1], [10, null], [10, 0], [12, null], [13, 0], [15, null], [17, 0], [17, 1], [17, 2], [18, null], [99, null]];
TABLES.forEach((ratings, table) => {
  // Les tables courtes n'éprouvent que quelques notes : les cas communs restent légers.
  for (const [maxParentalRating, maxParentalSubRating] of table < 2 ? RATED : RATED.filter((_, index) => index % 3 === 0)) {
    const controls: GuestParentalControls = { ...NONE, maxParentalRating, maxParentalSubRating, blockedTags: ["gore"], blockUnratedItems: ["Movie"] };
    // Les plafonds se croisent sur la table française ; ailleurs, un seul suffit.
    for (const ceiling of table === 0 ? ["none", 12] as const : table === 1 ? [10] as const : ["none"] as const) {
      add(`âge — table ${table}, note ${maxParentalRating}/${maxParentalSubRating}, plafond ${ceiling}`, { op: "age", ratings, controls, ceiling });
    }
    if (maxParentalRating !== null) add(`noms — table ${table}, ${maxParentalRating}/${maxParentalSubRating}`, { op: "names", ratings, score: maxParentalRating, subScore: maxParentalSubRating });
  }
});

for (const ceiling of [null, 0] as const) {
  for (const maxParentalRating of [null, 0, 16]) add(`âge — table 0, note ${maxParentalRating}, plafond ${ceiling}`, { op: "age", ratings: FR, controls: { ...NONE, maxParentalRating }, ceiling });
}
add("poser un palier garde le reste du contrôle", { op: "set", ratings: FR, controls: { ...NONE, maxParentalRating: 17, maxParentalSubRating: 1, blockedTags: ["gore"], blockUnratedItems: ["Movie"], accessSchedules: [{ dayOfWeek: "Everyday", startHour: 8, endHour: 20 }] } });
add("poser un palier sur une table vide", { op: "set", ratings: [], controls: NONE });

const LIBRARIES: ParentalLibraryOption[] = [
  { id: "0f8fad5b-d9cb-469f-a165-70867728950e", name: "Films", collectionType: "movies" },
  { id: "7C9E6679742540DE944BE07FC1F90AE7", name: "Séries", collectionType: "tvshows" },
  { id: "3f2504e04f8941d39a0c0305e82c3301", name: "Divers", collectionType: null },
];
const ALLOWED: (string[] | null)[] = [null, [], [LIBRARIES[0].id], ["0F8FAD5BD9CB469FA16570867728950E", "7c9e6679-7425-40de-944b-e07fc1f90ae7"], LIBRARIES.map((library) => library.id), ["inconnue"]];
for (const available of [LIBRARIES, LIBRARIES.slice(0, 1), []]) {
  ALLOWED.forEach((allowed, index) => {
    for (const toggle of [LIBRARIES[0].id, LIBRARIES[1].id.toLowerCase(), LIBRARIES[2].id, "inconnue"]) {
      add(`bibliothèques — ${available.length} proposées, permises ${index}, bascule ${toggle.slice(0, 8)}`, { op: "libraries", available, allowed, toggle });
    }
  });
}

const account = { canOwn: true, canJoin: false, reviewAccount: false, hasPin: false, personalSession: true };
const family = { profiles: [{ userId: "moi", kind: "owner" as const }, { userId: "0F8F-invite", kind: "guest" as const }] };
type Overview = NonNullable<FamilyPinReminderInput["overview"]>;
const overviews: (FamilyPinReminderInput["overview"])[] = [
  undefined, null,
  { account, family: null } as unknown as Overview,
  { account, family } as unknown as Overview,
  { account: { ...account, hasPin: true }, family } as unknown as Overview,
  { account: { ...account, reviewAccount: true }, family } as unknown as Overview,
  { account: { ...account, personalSession: false }, family } as unknown as Overview,
];
const hintStates: FamilyPinReminderInput["hints"][] = [undefined, null, { dismissed: [], known: [FAMILY_PIN_HINT] }, { dismissed: [FAMILY_PIN_HINT], known: [FAMILY_PIN_HINT, "trailerHelp"] }, { dismissed: [], known: ["trailerHelp"] }];
overviews.forEach((overview, i) => hintStates.forEach((hints, j) => {
  for (const userId of i === 3 ? [undefined, null, "", "moi", "0f8finvite"] : [undefined, "0f8finvite"]) {
    add(`rappel du PIN — vue ${i}, rappels ${j}, compte ${JSON.stringify(userId)}`, { op: "pinReminder", input: { overview, hints, ...(userId !== undefined && { userId }) } });
  }
}));

function run(input: Op): unknown {
  switch (input.op) {
    case "tiers": return { tiers: PARENTAL_AGE_TIERS, keys: PARENTAL_AGE_TIERS.map(parentalAgeKey), pinHint: FAMILY_PIN_HINT };
    case "age": {
      const choices = parentalAgeChoices(input.ratings);
      const current = currentParentalAge(choices, input.controls, input.ratings);
      const ceiling = input.ceiling === "none" ? null : { maxParentalRating: input.ceiling };
      return {
        choices, current, slots: parentalAgeSlots(choices, current),
        capped: choices.map((choice) => cappedByCeiling(choice, ceiling)),
        currentCapped: currentCappedByCeiling(choices, current, ceiling),
      };
    }
    case "set": return parentalAgeChoices(input.ratings).map((choice) => withParentalAge(input.controls, choice));
    case "names": return parentalRatingNames(input.ratings, input.score, input.subScore);
    case "libraries": return {
      rows: parentalLibraryRows(input.available, input.allowed),
      toggled: toggleParentalLibrary(input.available, input.allowed, input.toggle),
      count: parentalLibrariesCount(input.available, input.allowed),
    };
    case "pinReminder": return familyPinReminder(input.input);
  }
}

describe("contrôle parental simplifié et rappel du PIN — parité", () => {
  parityCases("family/parentalSimple.cases.json", INPUTS, run);
});
