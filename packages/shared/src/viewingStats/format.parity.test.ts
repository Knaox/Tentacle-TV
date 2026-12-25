/**
 * Parité des mises en forme des statistiques avec le cœur Rust
 * (`core/crates/tentacle-core/src/community/stats_view/format.rs`).
 */
import { describe } from "vitest";
import { parityCases } from "@tentacle-tv/core/parity";
import { formatStatNumber, formatStatPercent, formatWatchTime, heroFigure, type StatsLocale } from "./format";

const LOCALES: StatsLocale[] = ["fr", "en"];
const NUMBERS: Array<[number, number]> = [[0, 0], [7, 0], [1284, 0], [1234567, 0], [-4321, 0], [2.5, 1], [12.25, 1], [999.94, 1]];
const SHARES = [0, 0.004, 0.005, 0.0049, 0.324, 0.995, 1];
const SECONDS = [0, 30, 59, 60, 2700, 3600, 12000, 11999, 86400, 90000, 400000, 3599, 36000, 37000, 5400, 7200];

describe("mises en forme des statistiques — parité", () => {
  parityCases(
    "community/stats-format.cases.json",
    LOCALES.flatMap((locale) => [
      ...NUMBERS.map(([value, decimals]) => ({ name: `nombre ${value} (${decimals}) ${locale}`, input: { kind: "number", value, decimals, locale } })),
      ...SHARES.map((value) => ({ name: `part ${value} ${locale}`, input: { kind: "percent", value, decimals: 0, locale } })),
      ...SECONDS.map((value) => ({ name: `durée ${value} ${locale}`, input: { kind: "time", value, decimals: 0, locale } })),
      ...SECONDS.map((value) => ({ name: `héros ${value} ${locale}`, input: { kind: "hero", value, decimals: 0, locale } })),
    ]),
    ({ kind, value, decimals, locale }) => {
      const l = locale as StatsLocale;
      if (kind === "number") return formatStatNumber(value, l, decimals);
      if (kind === "percent") return formatStatPercent(value, l);
      if (kind === "time") return formatWatchTime(value, l);
      return heroFigure(value, l);
    },
  );
});
