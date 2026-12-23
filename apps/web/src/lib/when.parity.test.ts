/**
 * Parité des DATES DE L'APP avec le cœur Rust (`core/crates/tentacle-core/src/text/when.rs` ›
 * `format_when`) — cas communs `core/parity/text/when.cases.json`. La règle d'origine est
 * `Intl.DateTimeFormat`, appelé par le web avec ces options (`compatPresentation.ts` › `formatDay`,
 * `formatMoment`, les `toLocale*String` des pages) ; le décalage de l'appareil est rejoué en UTC
 * (l'instant décalé, écrit à l'heure UTC), pour des cas qui ne dépendent pas du fuseau de la machine.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";

type WhenStyle =
  | "day"
  | "moment"
  | "long"
  | "numeric"
  | "clock"
  | "monthYear"
  | "dayLong"
  | "dayMonth"
  | "dayMonthShort"
  | "weekdayDay";

interface WhenInput {
  at: number;
  offset: number;
  lang: "fr" | "en";
  style: WhenStyle;
}

const OPTIONS: Record<WhenStyle, Intl.DateTimeFormatOptions> = {
  day: { day: "numeric", month: "short", year: "numeric" },
  moment: { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" },
  long: { dateStyle: "long", timeStyle: "short" },
  numeric: {},
  clock: { hour: "2-digit", minute: "2-digit" },
  monthYear: { month: "long", year: "numeric" },
  dayLong: { dateStyle: "long" },
  dayMonth: { day: "numeric", month: "long" },
  dayMonthShort: { day: "numeric", month: "short" },
  weekdayDay: { weekday: "short", day: "numeric", month: "short" },
};

function formatWhen({ at, offset, lang, style }: WhenInput): string {
  return new Intl.DateTimeFormat(lang, { ...OPTIONS[style], timeZone: "UTC" }).format(new Date(at + offset * 60_000));
}

// Des instants qui couvrent minuit, midi, chaque mois, une année bissextile, l'époque.
const INSTANTS = [
  Date.UTC(2026, 8, 29, 11, 48),
  Date.UTC(2026, 8, 29, 23, 30),
  Date.UTC(2026, 0, 1, 0, 0),
  Date.UTC(2026, 1, 3, 12, 0),
  Date.UTC(2024, 1, 29, 12, 59),
  Date.UTC(2026, 2, 8, 13, 5),
  Date.UTC(2026, 3, 30, 9, 7),
  Date.UTC(2026, 4, 17, 0, 1),
  Date.UTC(2026, 5, 21, 18, 45),
  Date.UTC(2026, 6, 14, 22, 59),
  Date.UTC(2026, 7, 15, 7, 30),
  Date.UTC(2026, 9, 31, 23, 59),
  Date.UTC(2026, 10, 11, 11, 11),
  Date.UTC(2026, 11, 31, 12, 30),
  0,
];
const OFFSETS = [0, 60, 120, -300];
const STYLES: WhenStyle[] = [
  "day",
  "moment",
  "long",
  "numeric",
  "clock",
  "monthYear",
  "dayLong",
  "dayMonth",
  "dayMonthShort",
  "weekdayDay",
];

const INPUTS: WhenInput[] = [];
INSTANTS.forEach((at, index) => {
  const offset = OFFSETS[index % OFFSETS.length];
  for (const lang of ["fr", "en"] as const) for (const style of STYLES) INPUTS.push({ at, offset, lang, style });
});

const named = (inputs: WhenInput[]): ParityInput<WhenInput>[] =>
  inputs.map((input, index) => ({ name: `cas ${index + 1}`, input }));

// Un JOUR « AAAA-MM-JJ » (sans heure, sans fuseau) : chaque jour de la semaine, des mois courts et longs.
interface DayInput {
  ymd: string;
  lang: "fr" | "en";
  style: WhenStyle;
}
const DAYS = ["2026-11-20", "2026-09-01", "2026-05-03", "2026-02-28", "2024-02-29", "2026-12-31", "2027-01-04"];
const DAY_INPUTS: DayInput[] = [];
for (const ymd of DAYS) {
  for (const lang of ["fr", "en"] as const) {
    for (const style of ["day", "dayLong", "dayMonth", "dayMonthShort", "weekdayDay", "numeric", "monthYear"] as const) {
      DAY_INPUTS.push({ ymd, lang, style });
    }
  }
}
function formatDayText({ ymd, lang, style }: DayInput): string {
  const [year, month, day] = ymd.split("-").map(Number);
  return formatWhen({ at: Date.UTC(year, month - 1, day), offset: 0, lang, style });
}

describe("dates de l'app — parité", () => {
  parityCases("text/when.cases.json", named(INPUTS), formatWhen);
  parityCases(
    "text/whenDay.cases.json",
    DAY_INPUTS.map((input, index) => ({ name: `jour ${index + 1}`, input })),
    formatDayText,
  );
});
