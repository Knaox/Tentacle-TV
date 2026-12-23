/**
 * Parité du survol d'une carte HORS bibliothèque avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/cards/external.rs`) : chaque cas est
 * l'intention `library.externalCardOverlay` telle que la porte la reçoit.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { TitleMediaType, TitleRequestOffer } from "../search/pluginTitles";
import type { CardOverlaySurface } from "./cardOverlay";
import {
  externalCardActionEntries, externalMarkerFace, resolveExternalCardOverlay,
  type ExternalCardOverlayInput, type ExternalCardVariant,
} from "./externalCardOverlay";

interface Ask {
  card: ExternalCardOverlayInput;
  state?: { watchlist: boolean; favorite?: boolean };
  title?: { mediaType: TitleMediaType; tmdbId: number; name: string };
}

const view = ({ card, state, title }: Ask) => {
  const overlay = resolveExternalCardOverlay(card);
  return {
    overlay,
    entries: state ? externalCardActionEntries(overlay, state) : null,
    face: title ? externalMarkerFace(title, title.name) : null,
  };
};

const REQUESTS: Array<TitleRequestOffer | null> = [
  null,
  { mode: "direct", label: "Demander", href: null },
  { mode: "open", label: "Choisir les saisons", href: "/requests/tv/1399" },
];
const LIKES = [undefined, true, false];
const SURFACES: Array<CardOverlaySurface | undefined> = [undefined, "card", "preview"];
const STATES: Ask["state"][] = [
  undefined,
  { watchlist: false },
  { watchlist: true, favorite: true },
  { watchlist: true, favorite: false },
  { watchlist: false, favorite: true },
];
const TITLES: Ask["title"][] = [
  undefined,
  { mediaType: "movie", tmdbId: 603, name: "Matrix" },
  { mediaType: "tv", tmdbId: 1399, name: "Le Trône de fer" },
];

function asks(variant: ExternalCardVariant): Ask[] {
  const out: Ask[] = [];
  let n = 0;
  for (const request of REQUESTS) {
    for (const identified of [true, false]) {
      for (const likes of LIKES) {
        for (const surface of SURFACES) {
          out.push({ card: { variant, request, identified, likes, surface }, state: STATES[n % STATES.length], title: TITLES[n % TITLES.length] });
          n += 1;
        }
      }
    }
  }
  return out;
}

const INPUTS: ParityInput<{ cards: Ask[] }>[] = [
  { name: "aucune carte", input: { cards: [] } },
  { name: "affiche d'une recherche — toutes les combinaisons", input: { cards: asks("poster") } },
  { name: "recommandation — toutes les combinaisons", input: { cards: asks("reco") } },
];

describe("survol d'une carte hors bibliothèque — parité", () => {
  parityCases("library/external-card-overlay.cases.json", INPUTS, (input) => input.cards.map(view));
});
