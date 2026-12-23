/**
 * Parité du survol de carte avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/cards/overlay.rs`) : chaque cas est
 * l'intention `library.cardOverlay` telle que la porte la reçoit.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  cardActionEntries, resolveCardOverlay,
  type CardOverlayInput, type CardOverlaySurface, type CardOverlayVariant, type CardToggleStates,
} from "./cardOverlay";

interface Ask {
  card: CardOverlayInput;
  states?: CardToggleStates;
}

const view = ({ card, states }: Ask) => {
  const overlay = resolveCardOverlay(card);
  return { overlay, entries: states ? cardActionEntries(overlay, states) : null };
};

const BOOLS = [false, true];
const OPTIONAL = [undefined, true, false];
const SURFACES: Array<CardOverlaySurface | undefined> = [undefined, "card", "preview"];
const STATES: Array<CardToggleStates | undefined> = [
  undefined,
  { watchlist: false, favorite: false, watched: false },
  { watchlist: true, favorite: false, watched: true },
  { watchlist: false, favorite: true, watched: false },
  { watchlist: true, favorite: true, watched: true },
];

function asks(variant: CardOverlayVariant): Ask[] {
  const out: Ask[] = [];
  let n = 0;
  for (const inLibrary of BOOLS) {
    for (const playable of BOOLS) {
      for (const local of OPTIONAL) {
        for (const request of OPTIONAL) {
          for (const offline of OPTIONAL) {
            out.push({
              card: {
                variant, inLibrary, playable, local, request, offline,
                resume: OPTIONAL[n % 3],
                rateable: n % 2 === 0,
                surface: SURFACES[n % 5 % 3],
              },
              states: STATES[n % STATES.length],
            });
            n += 1;
          }
        }
      }
    }
  }
  return out;
}

const VARIANTS: CardOverlayVariant[] = ["poster", "landscape", "reco"];

const INPUTS: ParityInput<{ cards: Ask[] }>[] = [
  { name: "aucune carte", input: { cards: [] } },
  {
    name: "une affiche de la bibliothèque, lisible, notable",
    input: { cards: [{ card: { variant: "poster", inLibrary: true, playable: true, rateable: true } }] },
  },
  ...VARIANTS.map((variant) => ({ name: `variante « ${variant} » — toutes les combinaisons`, input: { cards: asks(variant) } })),
  ...VARIANTS.map((variant) => ({
    name: `variante « ${variant} » dans la mini-carte d'aperçu`,
    input: {
      cards: BOOLS.flatMap((playable) =>
        BOOLS.map((inLibrary): Ask => ({
          card: { variant, inLibrary, playable, rateable: true, offline: true, surface: "preview" },
          states: STATES[2],
        })),
      ),
    },
  })),
];

describe("survol de carte — parité", () => {
  parityCases("library/card-overlay.cases.json", INPUTS, (input) => input.cards.map(view));
});
