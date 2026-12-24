/**
 * Parité de « la page demande-t-elle Tendances actuelles en tête ? » avec le
 * cœur Rust (`core/crates/tentacle-core/src/discovery/reco_query.rs`,
 * `wants_trending_head`) — cas communs
 * `core/parity/discovery/wantsTrendingHead.cases.json`, posés par la porte.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { ServerCapabilitiesSource } from "@tentacle-tv/shared";
import { wantsTrendingHead } from "./trendingHeadRequest";

interface Input { config: unknown; settings: unknown; appAccepts: boolean }

const CASES: Input[] = [
  { config: { version: "1.31.0", capabilities: ["reco.trending"] }, settings: { trendingNow: true }, appAccepts: true },
  { config: { version: "1.31.0", capabilities: ["reco.trending"] }, settings: { trendingNow: false }, appAccepts: true },
  { config: { version: "1.31.0", capabilities: ["reco.trending"] }, settings: {}, appAccepts: true },
  { config: { version: "1.31.0", capabilities: ["reco.trending"] }, settings: null, appAccepts: true },
  { config: { version: "1.31.0", capabilities: ["reco.trending"] }, settings: { trendingNow: true }, appAccepts: false },
  { config: { version: "1.40.0", capabilities: ["reco.moviesRow"] }, settings: { trendingNow: true }, appAccepts: true },
  { config: { version: "1.40.0", capabilities: [] }, settings: { trendingNow: true }, appAccepts: true },
  { config: { version: "1.31.0" }, settings: { trendingNow: true }, appAccepts: true },
  { config: { version: "1.30.9" }, settings: { trendingNow: true }, appAccepts: true },
  { config: {}, settings: { trendingNow: true }, appAccepts: true },
  { config: null, settings: { trendingNow: true }, appAccepts: true },
  { config: undefined, settings: undefined, appAccepts: true },
];

const INPUTS: ParityInput<Input>[] = CASES.map((input, index) => ({ name: `cas ${index + 1}`, input }));

describe("tête des tendances — parité", () => {
  parityCases("discovery/wantsTrendingHead.cases.json", INPUTS, ({ config, settings, appAccepts }) =>
    wantsTrendingHead(config as ServerCapabilitiesSource | null | undefined, settings as { trendingNow?: boolean } | null | undefined, appAccepts));
});
