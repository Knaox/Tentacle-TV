/**
 * Parité des CLÉS de cache de la page « Pour vous » avec le cœur Rust
 * (`core/crates/tentacle-core/src/discovery/reco_query.rs`) — cas communs
 * `core/parity/discovery/*.cases.json`, posés au cœur par la porte. La requête
 * (`recoPageQuery`) et le retrait d'un titre (`removeRecoItem`) ne sont plus en
 * TypeScript : le cœur les fait (`discovery.recoPage`, `discovery.removeRecoItem`) —
 * leurs cas restent, figés, relus par le Rust.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { getRecoPageKey, normalizeProviderFilter, recoFilterKey } from "./useRecoPage";

const named = <I>(inputs: I[]): ParityInput<I>[] => inputs.map((input, index) => ({ name: `cas ${index + 1}`, input }));

const FILTERS: Array<number[] | null | undefined> = [
  undefined, null, [], [8], [415, 283, 8], [8, 8, 3, 3], [0, -4, 8], [1.5, 2, 2.5], [337, 1e3, 12], [3, 0, 3, -1, 2],
];

describe("demande de la page « Pour vous » — parité", () => {
  parityCases("discovery/normalizeProviderFilter.cases.json", named(FILTERS.map((ids) => ({ ids }))), ({ ids }) => normalizeProviderFilter(ids));
  parityCases("discovery/recoFilterKey.cases.json", named(FILTERS.map((ids) => ({ ids }))), ({ ids }) => recoFilterKey(ids));
  parityCases(
    "discovery/recoPageKey.cases.json",
    named([{ ids: [8, 3], trendingNow: false }, { ids: [8, 3], trendingNow: true }, { ids: null, trendingNow: true }, { ids: [], trendingNow: false }]),
    ({ ids, trendingNow }) => getRecoPageKey(ids, trendingNow),
  );
});
