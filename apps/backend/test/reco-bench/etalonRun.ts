/**
 * Le moteur face à l'ÉTALON (etalon/*.txt) : combien de bons conseils en tête, combien
 * d'intrus, et pourquoi les autres manquent. Chaque profil est servi QUATORZE jours de
 * suite, mémoire de l'affiché comprise : c'est ce que voit un compte qui revient, pas
 * seulement la première page.
 */
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { eventsOf, parseEtalonPairs, parseEtalonProfiles } from "../../src/services/reco/bench/benchEtalon";
import type { EtalonProfile, EtalonTitle } from "../../src/services/reco/bench/benchEtalon";
import { etalonScoreAt, median, missCauseOf, ranksOf } from "../../src/services/reco/bench/etalonMetrics";
import { epochDay, impressionFatigue, isPersonalRow } from "../../src/services/reco/impressions";
import type { ImpressionRow } from "../../src/services/reco/impressions";
import { hasEvidence } from "../../src/services/reco/rowFilters";
import { capRowDiversity } from "../../src/services/reco/rowCaps";
import type { SnapshotRow } from "../../src/services/reco/pageSnapshot";
import { universesOfFacets } from "../../src/services/reco/universes";
import type { BenchLibraryEntry, Persona } from "../../src/services/reco/bench/benchPersona";
import { computePersonaPool } from "./harness";
import type { PersonaPool } from "./harness";
import { ensureMetas } from "./composeLibrary";
import { resolveTitles } from "./resolve";

export const DAYS = 14;
const FIRST_DAY = Date.UTC(2026, 9, 13);
const dayKeyOf = (i: number) => new Date(FIRST_DAY + i * 86_400_000).toISOString().slice(0, 10);
/** Places de « Pour vous » : ce qui n'est pas dans trois fois ce rang ne peut pas y entrer. */
const DRAW_WINDOW = 81;

export interface EtalonFiles {
  profiles: EtalonProfile[];
  keyOf: (t: EtalonTitle) => string | null;
}

export async function loadEtalon(dir: string, files: string[], idsFile: string): Promise<EtalonFiles> {
  const profiles = files.flatMap((f) => (existsSync(join(dir, f)) ? parseEtalonProfiles(readFileSync(join(dir, f), "utf8")) : []));
  const { keyOf, missing } = await resolveTitles(profiles.flatMap((p) => [...p.history, ...p.advice, ...p.never]), idsFile);
  if (missing.length) console.log(`étalon : titres inconnus de TMDB, hors du compte : ${missing.join(", ")}`);
  return { profiles, keyOf };
}

export function personaOf(profile: EtalonProfile, keyOf: EtalonFiles["keyOf"], personas: readonly Persona[]): Persona {
  if (profile.fromPersona) {
    const known = personas.find((p) => p.id === profile.id);
    if (!known) throw new Error(`persona absent : ${profile.id}`);
    return known;
  }
  return { id: profile.id, label: profile.label, history: eventsOf(profile, keyOf), expected: [], avoid: [], avoidUniverses: profile.neverUniverses };
}

/** Quatorze jours servis de suite, la mémoire de l'affiché entre deux. */
export async function serveDays(run: PersonaPool, days = DAYS): Promise<SnapshotRow[][]> {
  const shown = new Map<string, ImpressionRow>();
  const out: SnapshotRow[][] = [];
  for (let i = 0; i < days; i++) {
    const today = epochDay(dayKeyOf(i));
    const fatigue = new Map<string, number>();
    for (const [key, row] of shown) {
      const f = impressionFatigue(row, today);
      if (f < 1) fatigue.set(key, f);
    }
    const rows = await run.servePage(dayKeyOf(i), fatigue);
    out.push(rows);
    for (const row of rows) {
      if (!isPersonalRow(row.key)) continue;
      for (const { key } of row.items) {
        const seen = shown.get(key);
        if (!seen) shown.set(key, { itemKey: key, firstDay: today, lastDay: today, daysShown: 1 });
        else if (seen.lastDay < today) shown.set(key, { ...seen, lastDay: today, daysShown: seen.daysShown + 1 });
      }
    }
  }
  return out;
}

export interface ProfileResult {
  id: string;
  adviceInPool: number;
  adviceTotal: number;
  medianRank: number | null;
  /** Conseils parmi les 30 premiers du classement (hors tirage et plafonds). */
  rankHits30: number;
  /** « Pour vous » : moyennes sur les jours — conseils dans les 10 et les 30, intrus dans les 30. */
  day1Hits10: number;
  hits10: number;
  hits30: number;
  intruders30: number;
  /** Page entière : conseils et intrus parmi les dix premiers de chaque rangée. */
  pageHits: number;
  pageIntruders: number;
  /** Part de « Pour vous » que la bibliothèque tient déjà (le reste est à demander). */
  libraryShare: number;
  causes: Record<string, number>;
  /** Ce qui a été servi, pour un jugement à l'aveugle : « Pour vous » aux deux bouts, et la tête de chaque rangée. */
  served: Record<"premier" | "quatorzieme" | "page", string[]>;
  report: string;
}

const mean = (v: number[]) => (v.length ? v.reduce((s, x) => s + x, 0) / v.length : 0);

export async function runProfile(etalon: EtalonFiles, profile: EtalonProfile, persona: Persona, library: readonly BenchLibraryEntry[], population: readonly Persona[], now: number, opts: { warm: boolean; includeVigie: boolean }): Promise<{ result: ProfileResult; run: PersonaPool; served: SnapshotRow[][] }> {
  const { keyOf } = etalon;
  let run = await computePersonaPool(persona, library, population, now, opts.includeVigie);
  if (opts.warm) {
    // Régime établi : le serveur finit par connaître la fiche de tout son vivier (metaCrawler).
    await ensureMetas([...run.pool.entries.map((e) => ({ mediaType: e.candidate.mediaType, tmdbId: e.candidate.tmdbId })), ...run.wanted]);
    run = await computePersonaPool(persona, library, population, now, opts.includeVigie);
  }
  const served = await serveDays(run);
  const byKey = new Map(run.pool.entries.map((e, i) => [e.candidate.key, { entry: e, rank: i }]));
  const advice = profile.advice.map((a) => ({ ...a, key: keyOf(a) })).filter((a): a is typeof a & { key: string } => !!a.key && !run.exclude.has(a.key));
  const adviceKeys = new Set(advice.map((a) => a.key));
  const neverKeys = new Map(profile.never.map((n) => [keyOf(n) ?? "", n.why]));
  const isNever = (key: string) => {
    if (neverKeys.has(key)) return true;
    const e = byKey.get(key)?.entry;
    return !!e && !adviceKeys.has(key) && universesOfFacets(e.candidate.facets.map((f) => f.key)).some((u) => profile.neverUniverses.includes(u));
  };
  const rowOf = (rows: SnapshotRow[], key: string) => rows.find((r) => r.key === key)?.items ?? [];
  const forYou = served.map((rows) => rowOf(rows, "forYou"));
  const top10 = forYou.map((items) => etalonScoreAt(items, 10, adviceKeys, isNever));
  const all30 = forYou.map((items) => etalonScoreAt(items, 30, adviceKeys, isNever));
  const heads = served.map((rows) => [...new Map(rows.flatMap((r) => r.items.slice(0, 10)).map((i) => [i.key, i])).values()]);
  const page = heads.map((items) => etalonScoreAt(items, items.length, adviceKeys, isNever));
  const ranked = run.pool.entries.filter((e) => !run.exclude.has(e.candidate.key) && hasEvidence(e));
  const ranks = ranksOf(advice.map((a) => a.key), ranked.map((e) => e.candidate.key));
  const kept = new Set(capRowDiversity(ranked, 27).map((e) => e.candidate.key));
  const everServed = new Set(forYou.flatMap((items) => items.map((i) => i.key)));
  const causes: Record<string, number> = {};
  const lines = [`# ${profile.label} (${profile.id})`, "", "## Conseils de l'étalon", ""];
  advice.forEach((a, i) => {
    const cause = missCauseOf({ served: everServed.has(a.key), poolRank: ranks[i], window: DRAW_WINDOW, capped: !kept.has(a.key) });
    causes[cause] = (causes[cause] ?? 0) + 1;
    const b = byKey.get(a.key)?.entry.breakdown;
    lines.push(`- ${a.title} (${a.year}) : ${cause} · rang ${ranks[i] ?? "—"}` + (b ? ` · ${b.total.toFixed(2)} = prox ${(b.relevance ?? 0).toFixed(2)} graines ${(b.seedSupport ?? 0).toFixed(2)} qual ${b.quality.toFixed(2)} cal ${(b.calibration ?? 0).toFixed(2)} refus ${(b.negative ?? 0).toFixed(2)} avers ${(b.aversion ?? 0).toFixed(2)} barre ${(b.qualityGap ?? 0).toFixed(2)} · ${(b.topAnchors ?? []).slice(0, 2).map((t) => t.title).join(" / ")}` : ""));
  });
  lines.push("", "## Tête du classement (40)", "");
  ranked.slice(0, 40).forEach((e, i) => {
    const b = e.breakdown;
    const mark = adviceKeys.has(e.candidate.key) ? "+" : isNever(e.candidate.key) ? "!" : " ";
    lines.push(`${i + 1}. ${mark} ${e.candidate.title} (${e.candidate.year}) ${e.candidate.mediaType} · ${b.total.toFixed(2)} = prox ${(b.relevance ?? 0).toFixed(2)} graines ${(b.seedSupport ?? 0).toFixed(2)} qual ${b.quality.toFixed(2)} cal ${(b.calibration ?? 0).toFixed(2)} refus ${(b.negative ?? 0).toFixed(2)} · v${e.candidate.voteCount} · ${(b.topAnchors ?? []).slice(0, 2).map((t) => t.title).join(" / ")}`);
  });
  for (const day of [0, DAYS - 1]) {
    lines.push("", `## La page, jour ${day + 1}`, "");
    for (const row of served[day]) {
      lines.push(`- **${row.key}${row.seedTitle ? ` — ${row.seedTitle}` : ""}** : ${row.items.slice(0, row.key === "forYou" ? 30 : 10).map((i) => `${adviceKeys.has(i.key) ? "+" : isNever(i.key) ? "!" : ""}${i.title}`).join(" · ")}`);
    }
  }
  const named = (items: SnapshotRow["items"]) => items.map((i) => `${i.key}|${i.title} (${i.year ?? "?"})${i.mediaType === "tv" ? " tv" : ""}`);
  return {
    run, served,
    result: {
      id: profile.id, adviceTotal: advice.length, adviceInPool: ranks.filter((r) => r !== null).length,
      medianRank: median(ranks.map((r) => r ?? 2000)), rankHits30: ranks.filter((r) => r !== null && r < 30).length,
      day1Hits10: top10[0].hits, hits10: mean(top10.map((s) => s.hits)), hits30: mean(all30.map((s) => s.hits)),
      intruders30: mean(all30.map((s) => s.intruders.length)), pageHits: mean(page.map((s) => s.hits)), pageIntruders: mean(page.map((s) => s.intruders.length)),
      libraryShare: mean(forYou.map((items) => items.filter((i) => i.jellyfinItemId).length / Math.max(1, items.length))),
      served: { premier: named(forYou[0]), quatorzieme: named(forYou[DAYS - 1]), page: served[0].filter((r) => r.key !== "forYou").flatMap((r) => named(r.items.slice(0, 5)).map((l) => `${l}|${r.key.split(":")[0]}`)) },
      causes, report: lines.join("\n"),
    },
  };
}

/** « Il a aimé X » : un compte qui n'a que ce titre, et le classement de son vivier. */
export async function runPairs(dir: string, idsFile: string, library: readonly BenchLibraryEntry[], now: number, pick: (i: number, heldOut: boolean) => boolean, warm: boolean): Promise<Array<{ title: string; hits10: number; hits20: number; total: number; inPool: number; intruders: string[]; top: string[] }>> {
  const pairs = parseEtalonPairs(readFileSync(join(dir, "titres.txt"), "utf8"));
  const { keyOf } = await resolveTitles(pairs.flatMap((p) => [p.title, ...p.advice, ...p.never]), idsFile);
  const out = [];
  for (const [i, pair] of pairs.entries()) {
    const key = keyOf(pair.title);
    if (!key || !pick(i, pair.heldOut)) continue;
    const persona: Persona = { id: `titre-${i}`, label: pair.title.title, history: [{ key, signal: "loved", daysAgo: 20 }], expected: [], avoid: [] };
    let run = await computePersonaPool(persona, library, [], now);
    if (warm) {
      await ensureMetas([...run.pool.entries.slice(0, 400).map((e) => ({ mediaType: e.candidate.mediaType, tmdbId: e.candidate.tmdbId })), ...run.wanted]);
      run = await computePersonaPool(persona, library, [], now);
    }
    const ranked = run.pool.entries.filter((e) => hasEvidence(e));
    const advice = pair.advice.map(keyOf).filter((k): k is string => !!k && k !== key);
    const ranks = ranksOf(advice, ranked.map((e) => e.candidate.key));
    const never = new Set(pair.never.map(keyOf));
    out.push({
      title: pair.title.title, total: advice.length, inPool: ranks.filter((r) => r !== null).length,
      hits10: ranks.filter((r) => r !== null && r < 10).length, hits20: ranks.filter((r) => r !== null && r < 20).length,
      intruders: ranked.slice(0, 20).filter((e) => never.has(e.candidate.key)).map((e) => e.candidate.title),
      top: ranked.slice(0, 12).map((e) => `${advice.includes(e.candidate.key) ? "+" : ""}${e.candidate.title}`),
    });
  }
  return out;
}

export function writeReport(dir: string, name: string, body: string): void {
  mkdirSync(dir, { recursive: true });
  writeFileSync(join(dir, name), body);
}
