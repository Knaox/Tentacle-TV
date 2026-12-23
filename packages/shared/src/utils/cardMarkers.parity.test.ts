/**
 * Parité des marqueurs de carte avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/cards/markers.rs`) : chaque cas est
 * l'intention `library.cardMarkers` (ou `library.cardStatusPill`) telle que la
 * porte la reçoit, et ce que le TypeScript en rend.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MediaItem, UserItemData } from "../types/media";
import {
  cardMarkerLabelParts, isEmptyCardMarkers, resolveCardMarkers, statusPillWidth, topLabelInsetRight,
  type CardMarkerInput,
} from "./cardMarkers";

const item = (data?: Partial<UserItemData>): MediaItem =>
  ({ Id: "i1", Name: "Titre", Type: "Movie", ...(data ? { UserData: data } : {}) }) as MediaItem;

const view = (input: CardMarkerInput) => {
  const markers = resolveCardMarkers(input);
  return { markers, empty: isEmptyCardMarkers(markers), labelParts: cardMarkerLabelParts(markers) };
};

const RATINGS = [null, 0, -1, 0.04, 7.538, 8, 8.25, 8.75, 8.15, 9.95, 10];
const SCORES = [undefined, null, 0, 0.4, 0.5, 1, 7, 7.5, 9.49, 10, 10.4, 10.5, 11, -3];
const USER_DATA: Array<Partial<UserItemData> | undefined> = [
  undefined,
  {},
  { Played: true },
  { Played: false, IsFavorite: true },
  { Likes: true },
  { Likes: null, IsFavorite: false, Played: true },
  { Likes: false, IsFavorite: true, Played: true },
  { Likes: true, IsFavorite: true, Played: true, PlaybackPositionTicks: 12, PlayCount: 2 },
];
const FLAGS = [undefined, true, false];
const DEVICES = [undefined, null, "all", "some"] as const;

const cards: CardMarkerInput[] = [];
let n = 0;
for (const data of USER_DATA) {
  for (const inWatchlist of FLAGS) {
    for (const isFavorite of FLAGS) {
      cards.push({
        item: item(data),
        communityRating: RATINGS[n % RATINGS.length],
        userScore: SCORES[n % SCORES.length],
        inWatchlist,
        isFavorite,
        device: DEVICES[n % DEVICES.length],
      });
      n += 1;
    }
  }
}

const INPUTS: ParityInput<{ cards: CardMarkerInput[] }>[] = [
  { name: "aucune carte", input: { cards: [] } },
  { name: "une carte sans rien : vide", input: { cards: [{ item: item(), communityRating: null }] } },
  ...RATINGS.map((communityRating) => ({
    name: `note globale ${String(communityRating)}`,
    input: { cards: [{ item: item(), communityRating }] },
  })),
  ...SCORES.map((userScore) => ({
    name: `note de l'utilisateur ${String(userScore)}`,
    input: { cards: [{ item: item({ Played: true }), communityRating: 7.2, userScore }] },
  })),
  { name: "états lus sur la carte, sur la série, et l'appareil — toutes les combinaisons", input: { cards } },
];

describe("marqueurs de carte — parité", () => {
  parityCases("library/card-markers.cases.json", INPUTS, (input) => input.cards.map(view));

  const PILLS: ParityInput<{ glyphs: number; inset: number }>[] = [0, 1, 2, 3, 4].flatMap((glyphs) =>
    [0, 6, 8.5].map((inset) => ({ name: `${glyphs} glyphe(s), marge ${inset}`, input: { glyphs, inset } })),
  );
  parityCases("library/card-status-pill.cases.json", PILLS, ({ glyphs, inset }) => ({
    width: statusPillWidth(glyphs),
    insetRight: topLabelInsetRight(glyphs, inset),
  }));
});
