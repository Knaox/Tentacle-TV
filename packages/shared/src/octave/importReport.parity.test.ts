/**
 * Parité du BILAN d'import avec le cœur Rust (`core/crates/tentacle-core/src/octave/import/flow.rs` › `report_of`) —
 * cas communs `core/parity/octave/import-report.cases.json` : un résultat du cœur (titres de la bibliothèque,
 * absents, certains réservés ou refusés à la source) et ce que l'extension en a fait (rien, refus de l'opération, ou
 * fait : titres pris, fichiers du compte, motifs par titre, titres jamais confiés). La sortie : « X sur N », les
 * parts, le refus, les motifs comptés, le repli, et les titres listés (index, titre, artistes, motif).
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { ImportAbsentTrack, ImportSkipReason } from "../music";
import { seededRandom } from "./octaveParityKit.parity.test";
import { importReport, missingOf, type ImportOutsideOutcome } from "./importReport";

type Outside = { kind: "none" } | { kind: "refused"; reason: string | null } | { kind: "done"; added: number; own: number; skipped: [number, ImportSkipReason][]; overflow: number[] };
type Input = { result: { total: number; added: number; absent: ImportAbsentTrack[] }; outside: Outside };

const SAID: ImportSkipReason[] = ["notFound", "quota", "notAllowed", "unavailable", "duplicate"];
const REASONS = ["quota", "forbidden", "notFound", "unavailable", "failed", null];

function cases(): ParityInput<Input>[] {
  const out: ParityInput<Input>[] = [];
  for (let seed = 1; seed <= 40; seed += 1) {
    const rand = seededRandom(seed * 4_391);
    const count = Math.floor(rand() * (seed % 7 === 0 ? 320 : 9));
    const absent: ImportAbsentTrack[] = Array.from({ length: count }, (_, i) => ({
      index: count * 2 - i * 2, title: `T${i}`, artists: ["A"], album: null, durationMs: null, isrc: null, position: 0,
      ...(rand() < 0.15 ? { sourceBlocked: rand() < 0.5 ? "region" : "refused" } : {}),
    }) as ImportAbsentTrack);
    const added = Math.floor(rand() * 20);
    const pick = rand();
    let outside: Outside;
    if (pick < 0.25) outside = { kind: "none" };
    else if (pick < 0.45) outside = { kind: "refused", reason: REASONS[Math.floor(rand() * REASONS.length)] ?? null };
    else {
      const skipped: [number, ImportSkipReason][] = absent.filter(() => rand() < 0.4).map((t) => [t.index, SAID[Math.floor(rand() * SAID.length)]!]);
      const overflow = absent.filter(() => rand() < 0.05).map((t) => t.index);
      for (const index of overflow) skipped.push([index, "extensionLimit"]);
      const took = Math.max(0, absent.length - skipped.length);
      outside = { kind: "done", added: took, own: Math.floor(rand() * (took + 2)), skipped, overflow };
    }
    out.push({ name: `bilan n° ${seed}`, input: { result: { total: added + count + Math.floor(rand() * 3), added, absent }, outside } });
  }
  return out;
}

describe("parité — le bilan d'un import", () => {
  parityCases("octave/import-report.cases.json", cases(), ({ result, outside }) => {
    const outcome: ImportOutsideOutcome =
      outside.kind === "done" ? { kind: "done", skipped: new Map(outside.skipped) } : outside.kind === "refused" ? { kind: "refused", reason: outside.reason as never } : { kind: "none" };
    const missing = missingOf(result.absent, outcome);
    const report = importReport({
      total: result.total,
      inLibrary: result.added,
      outside: outside.kind === "done" ? outside.added : 0,
      own: outside.kind === "done" ? outside.own : 0,
      missing,
    });
    return {
      kept: report.kept, total: report.total, parts: report.parts, outsideRefused: outside.kind === "refused",
      reasons: report.reasons, folded: report.folded, unlisted: report.unlisted,
      listed: report.listed.map((t) => ({ index: t.index, title: t.title, artists: t.artists, reason: t.reason })),
    };
  });
});
