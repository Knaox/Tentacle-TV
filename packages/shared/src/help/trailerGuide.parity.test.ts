/**
 * Parité du guide « Bandes-annonces » avec le cœur Rust
 * (`core/crates/tentacle-core/src/discovery/guide.rs`) : le modèle entier, ses
 * liens RÉSOLUS pour un compte et une plateforme — `core/parity/discovery/trailerGuide.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  TRAILER_GUIDE_NOTES, TRAILER_GUIDE_PARTS, TRAILER_GUIDE_PATH, TRAILER_GUIDE_SOURCES, TRAILER_GUIDE_STEPS, resolveGuideLink,
  trailerGuideHref, type TrailerGuideLinkContext,
} from "./trailerGuide";

function model(ctx: TrailerGuideLinkContext) {
  return {
    path: TRAILER_GUIDE_PATH,
    parts: TRAILER_GUIDE_PARTS.map((part) => ({ part, href: trailerGuideHref(part) })),
    sources: TRAILER_GUIDE_SOURCES,
    notes: TRAILER_GUIDE_NOTES,
    steps: TRAILER_GUIDE_STEPS.map((step) => ({
      id: step.id,
      titleKey: step.titleKey,
      paragraphKeys: step.paragraphKeys,
      exampleKey: step.exampleKey,
      optional: step.optional,
      links: step.links.map((link) => ({ labelKey: link.labelKey, target: resolveGuideLink(link, ctx) })),
    })),
  };
}

const CONTEXTS: TrailerGuideLinkContext[] = [
  { isAdmin: false, jellyfinUrl: "https://jf.example.org", adminOrigin: "app" },
  { isAdmin: true, jellyfinUrl: "https://jf.example.org/", adminOrigin: "app" },
  { isAdmin: true, jellyfinUrl: null, adminOrigin: "https://tentacle.example.org//" },
  { isAdmin: true, jellyfinUrl: "http://192.168.1.20:8096", adminOrigin: null },
];

// L'entrée est celle de l'intention du cœur (`discovery.trailerGuide { context }`).
const cases: ParityInput<{ context: TrailerGuideLinkContext }>[] = CONTEXTS.map((context, index) => ({ name: `contexte ${index + 1}`, input: { context } }));

describe("guide des bandes-annonces — parité", () => {
  parityCases("discovery/trailerGuide.cases.json", cases, ({ context }) => model(context));
});
