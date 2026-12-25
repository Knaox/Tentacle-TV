/**
 * Parité de la page d'une personne avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/detail/person_page.rs`) : la vie, la
 * biographie et son pli, les facettes de la filmographie et son décor. Chaque
 * cas est une intention `library.*` telle que la porte la reçoit.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { backdropSource, filmographyFacets, type FilmographyEntry } from "./filmography";
import { biographyParagraphs, personLife, type CalendarDate, type PersonDetails } from "./personProfile";

/** Le pli de `PersonBiography.tsx` (ancien web) : les premiers paragraphes tant qu'ils tiennent en 500 signes. */
function fold(paragraphs: string[]): { folded: number; foldable: boolean } {
  if (paragraphs.length === 0) return { folded: 0, foldable: false };
  let folded = 1;
  for (let len = paragraphs[0].length; folded < paragraphs.length && len + paragraphs[folded].length <= 500; folded++) {
    len += paragraphs[folded].length;
  }
  return { folded, foldable: folded < paragraphs.length || paragraphs[0].length > 500 };
}

const TODAY: CalendarDate = { year: 2026, month: 11, day: 14 };
const person = (extra: Partial<PersonDetails>): PersonDetails => ({ Id: "p", Name: "Personne", ...extra });
const long = (n: number, c = "a"): string => c.repeat(n);

type ProfileInput = { details: PersonDetails | null | undefined; today: CalendarDate };
const PROFILES: ParityInput<ProfileInput>[] = [
  { name: "fiche absente", input: { details: null, today: TODAY } },
  { name: "fiche non donnée", input: { details: undefined, today: TODAY } },
  { name: "rien de connu", input: { details: person({}), today: TODAY } },
  { name: "vivant, anniversaire passé", input: { details: person({ PremiereDate: "1964-09-02T00:00:00.0000000Z" }), today: TODAY } },
  { name: "vivant, anniversaire à venir", input: { details: person({ PremiereDate: "1964-12-25T00:00:00.0000000Z" }), today: TODAY } },
  { name: "vivant, anniversaire aujourd'hui", input: { details: person({ PremiereDate: "1964-11-14T00:00:00.0000000Z" }), today: TODAY } },
  { name: "vivant, anniversaire demain", input: { details: person({ PremiereDate: "1964-11-15T00:00:00.0000000Z" }), today: TODAY } },
  { name: "mort : l'âge au décès", input: { details: person({ PremiereDate: "1904-01-18T00:00:00.0000000Z", EndDate: "1986-11-29T00:00:00.0000000Z" }), today: TODAY } },
  { name: "mort la veille de son anniversaire", input: { details: person({ PremiereDate: "1904-01-18T00:00:00.0000000Z", EndDate: "1986-01-17T00:00:00.0000000Z" }), today: TODAY } },
  { name: "décès sans naissance", input: { details: person({ EndDate: "1986-11-29T00:00:00.0000000Z" }), today: TODAY } },
  { name: "saisie décalée d'un fuseau : le jour le plus proche", input: { details: person({ PremiereDate: "1904-01-17T23:00:00.0000000Z" }), today: TODAY } },
  { name: "saisie à midi passé : le lendemain", input: { details: person({ PremiereDate: "1904-01-17T12:00:00Z" }), today: TODAY } },
  { name: "saisie avant midi : le jour même", input: { details: person({ PremiereDate: "1904-01-17T11:59:59Z" }), today: TODAY } },
  { name: "date sans heure", input: { details: person({ PremiereDate: "1970-01-01" }), today: TODAY } },
  { name: "avant 1970", input: { details: person({ PremiereDate: "1899-12-31T00:00:00.0000000Z", EndDate: "1969-12-31T00:00:00Z" }), today: TODAY } },
  { name: "29 février", input: { details: person({ PremiereDate: "2000-02-29T00:00:00Z" }), today: { year: 2025, month: 2, day: 28 } } },
  { name: "avant 1800 : écartée", input: { details: person({ PremiereDate: "1799-12-31T00:00:00Z" }), today: TODAY } },
  { name: "1800 : gardée, mais l'âge dépasse", input: { details: person({ PremiereDate: "1800-01-01T00:00:00Z" }), today: TODAY } },
  { name: "129 ans : gardé", input: { details: person({ PremiereDate: "1897-01-01T00:00:00Z" }), today: TODAY } },
  { name: "130 ans : écarté", input: { details: person({ PremiereDate: "1896-11-14T00:00:00Z" }), today: TODAY } },
  { name: "né après aujourd'hui : âge écarté", input: { details: person({ PremiereDate: "2030-01-01T00:00:00Z" }), today: TODAY } },
  { name: "date illisible", input: { details: person({ PremiereDate: "hier", EndDate: "" }), today: TODAY } },
  { name: "date blanche", input: { details: person({ PremiereDate: "   " }), today: TODAY } },
  { name: "lieu : le premier non vide, rogné", input: { details: person({ ProductionLocations: ["", "   ", "  Horfield, Bristol, England, UK  ", "Ailleurs"] }), today: TODAY } },
  { name: "lieu : rien que du vide", input: { details: person({ ProductionLocations: ["", " "] }), today: TODAY } },
  { name: "lieu : des valeurs qui ne sont pas du texte", input: { details: person({ ProductionLocations: [null, 4, "Lyon"] as unknown as string[] }), today: TODAY } },
  { name: "biographie : un paragraphe", input: { details: person({ Overview: "Une seule ligne." }), today: TODAY } },
  { name: "biographie : retours simples et lignes vides", input: { details: person({ Overview: "Premier\nsuite du premier.\n\nDeuxième.\r\n\r\n\r\nTroisième  \n   avec des blancs.\n \n  \nQuatrième." }), today: TODAY } },
  { name: "biographie : retours de chariot seuls", input: { details: person({ Overview: "Un.\r\rDeux.\rencore deux." }), today: TODAY } },
  { name: "biographie : blancs et espaces insécables", input: { details: person({ Overview: "  \n\n Un mot. \n \nDeux\ttabulé.\n\n  " }), today: TODAY } },
  { name: "biographie : vide", input: { details: person({ Overview: "" }), today: TODAY } },
  { name: "biographie : que des blancs", input: { details: person({ Overview: " \n \n\t\n" }), today: TODAY } },
  { name: "biographie : le premier paragraphe dépasse le pli", input: { details: person({ Overview: long(501) }), today: TODAY } },
  { name: "biographie : le premier tient pile", input: { details: person({ Overview: long(500) }), today: TODAY } },
  { name: "biographie : deux tiennent pile, le troisième non", input: { details: person({ Overview: `${long(300)}\n\n${long(200, "b")}\n\n${long(1, "c")}` }), today: TODAY } },
  { name: "biographie : le deuxième déborde d'un signe", input: { details: person({ Overview: `${long(300)}\n\n${long(201, "b")}` }), today: TODAY } },
  { name: "biographie : tout tient", input: { details: person({ Overview: "Un.\n\nDeux.\n\nTrois." }), today: TODAY } },
  { name: "biographie : des signes hors du plan de base", input: { details: person({ Overview: `${"😀".repeat(250)}\n\nSuite.` }), today: TODAY } },
  { name: "biographie : pas un texte", input: { details: person({ Overview: 12 as unknown as string }), today: TODAY } },
];

type Item = FilmographyEntry["item"];
const title = (id: string, type: string, extra: Partial<Item> = {}): Item => ({ Id: id, Name: id, Type: type, ...extra });
const entry = (item: Item, role: string | null = null): FilmographyEntry => ({ item, role });
const FILMOGRAPHIES: ParityInput<{ entries: FilmographyEntry[] }>[] = [
  { name: "aucun titre", input: { entries: [] } },
  { name: "sans rôles ni décors (Jellyfin seul)", input: { entries: [entry(title("m1", "Movie")), entry(title("s1", "Series")), entry(title("b1", "BoxSet"))] } },
  {
    name: "rôles : le plus tenu d'abord, l'ordre des rôles à égalité",
    input: {
      entries: [
        entry(title("m1", "Movie"), "Director"), entry(title("m2", "Movie"), "Actor"), entry(title("m3", "Movie"), "Writer"),
        entry(title("s1", "Series"), "Writer"), entry(title("s2", "Series"), "GuestStar"), entry(title("m4", "Movie"), "Composer"),
      ],
    },
  },
  {
    name: "rôles inconnus, vides, absents",
    input: {
      entries: [
        entry(title("m1", "Movie"), "Stunt"), entry(title("m2", "Movie"), ""), entry(title("m3", "Movie"), null),
        entry(title("m4", "Movie"), "Producer"), entry(title("m5", "Movie"), "Cascadeur"), entry(title("m6", "Movie"), "Creator"),
      ],
    },
  },
  {
    name: "décor : le mieux noté parmi ceux qui en ont un",
    input: {
      entries: [
        entry(title("m1", "Movie", { CommunityRating: 9.5 })),
        entry(title("m2", "Movie", { CommunityRating: 7.1, BackdropImageTags: ["a"] })),
        entry(title("m3", "Movie", { CommunityRating: 8.4, BackdropImageTags: ["b"] })),
        entry(title("m4", "Movie", { CommunityRating: 8.4, BackdropImageTags: ["c"] })),
        entry(title("m5", "Movie", { CommunityRating: 9.9, BackdropImageTags: [] })),
      ],
    },
  },
  { name: "décor : sans note, le premier", input: { entries: [entry(title("m1", "Movie", { BackdropImageTags: ["a"] })), entry(title("m2", "Movie", { BackdropImageTags: ["b"] }))] } },
  { name: "décor : aucun", input: { entries: [entry(title("m1", "Movie", { CommunityRating: 8 })), entry(title("m2", "Series", { BackdropImageTags: [] }))] } },
];

describe("page d'une personne — parité", () => {
  parityCases("library/person-profile.cases.json", PROFILES, ({ details, today }) => {
    const biography = biographyParagraphs(details?.Overview);
    return { life: personLife(details, today), biography, ...fold(biography) };
  });
  parityCases("library/person-facets.cases.json", FILMOGRAPHIES, ({ entries }) => ({
    facets: filmographyFacets(entries),
    backdropId: backdropSource(entries)?.Id ?? null,
  }));
});
