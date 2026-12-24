/**
 * Parité du rappel « Vous ne voyez pas les bandes-annonces ? » et du
 * diagnostic mis en mots avec le cœur Rust
 * (`core/crates/tentacle-core/src/discovery/trailers.rs`) — cas communs
 * `core/parity/discovery/*.cases.json`, posés au cœur par la porte.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { TrailerReadiness } from "../jellyfinCompat/setupContract";
import { describeTrailerReadiness, shouldShowTrailerHint, type TrailerHintInput } from "./trailerHint";

const named = <I>(inputs: I[]): ParityInput<I>[] => inputs.map((input, index) => ({ name: `cas ${index + 1}`, input }));

const BAD = { state: "misconfigured", reasons: ["few-trailers"], coverage: 0.124 } as unknown as TrailerReadiness;
const GOOD = { state: "ready", reasons: [] } as unknown as TrailerReadiness;
const base: TrailerHintInput = { itemType: "Movie", trailerVisible: false, trailerSettled: true, readiness: BAD, dismissed: false };

const READINESS: unknown[] = [
  GOOD, BAD, { state: "unknown", reasons: [] }, null, undefined,
  { state: "misconfigured", reasons: ["few-trailers", "tmdb-plugin-disabled", "tmdb-fetcher-disabled"], coverage: 0.005 },
  { state: "misconfigured", reasons: ["tmdb-fetcher-disabled"] },
  { state: "misconfigured", reasons: ["few-trailers"] },
  { state: "misconfigured", reasons: ["few-trailers"], coverage: 0.995 },
  { state: "misconfigured", reasons: ["raison-de-demain"], coverage: 0.4 },
  { state: "misconfigured", reasons: [] },
];

describe("rappel des bandes-annonces — parité", () => {
  parityCases(
    "discovery/shouldShowTrailerHint.cases.json",
    named<{ input: TrailerHintInput }>([
      base, { ...base, itemType: "Series" }, { ...base, itemType: "Episode" }, { ...base, itemType: undefined },
      { ...base, trailerVisible: true }, { ...base, trailerSettled: false }, { ...base, dismissed: true },
      { ...base, dismissed: undefined }, { ...base, readiness: GOOD }, { ...base, readiness: null },
      { ...base, readiness: undefined }, { ...base, readiness: { state: "unknown", reasons: [] } as unknown as TrailerReadiness },
    ].map((input) => ({ input }))),
    ({ input }) => shouldShowTrailerHint(input),
  );
  parityCases(
    "discovery/describeTrailerReadiness.cases.json",
    named(READINESS.map((readiness) => ({ readiness }))),
    ({ readiness }) => describeTrailerReadiness(readiness as TrailerReadiness | null | undefined),
  );
});
