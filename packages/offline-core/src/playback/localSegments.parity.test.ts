/**
 * Parité de la relecture de `segments.json` avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/local_playback/local_segments.rs`) :
 * le contrat relu tel quel, l'ancien format résolu, le fichier absent.
 */
import { describe } from "vitest";
import type { MediaItem } from "@tentacle-tv/shared";
import { resolveLocalSegmentsPayload } from "./localSegments";

import { parityCases } from "@tentacle-tv/core/parity";

/** Un flottant calculé s'écrit en texte : le Rust le compare au chiffre près (`parity_exact.rs`). */
const exact = <T>(value: T): unknown =>
  JSON.parse(JSON.stringify(value), (_key, item: unknown) => (typeof item === "number" && !Number.isInteger(item) ? `f64:${item}` : item));

const ticks = (ms: number) => ms * 10_000;
type Json = Record<string, unknown>;

const CONTRACT: Json = {
  version: 1, itemId: "ep-1", runtimeMs: 1_440_000, libraryId: null, resolvedAt: "",
  segments: [{ type: "Recap", startMs: 0, endMs: 30_000, source: "jellyfin", endsAtMediaEnd: false, hasContentAfter: true }],
};
const RAWS: Array<{ label: string; raw?: unknown }> = [
  { label: "fichier absent" },
  { label: "null", raw: null },
  { label: "contrat v1", raw: CONTRACT },
  { label: "contrat v1 en analyse, d'un autre titre", raw: { ...CONTRACT, itemId: "autre", libraryId: "lib", resolvedAt: "2026-10-01T00:00:00.000Z", analysisPending: true } },
  { label: "contrat d'une autre version, avec d'anciennes clés", raw: { ...CONTRACT, version: 2, mediaSegments: { Items: [{ Type: "Intro", StartTicks: 0, EndTicks: ticks(90_000) }] } } },
  { label: "ancien format : API native", raw: { mediaSegments: { Items: [{ Type: "Intro", StartTicks: 0, EndTicks: ticks(90_000) }] }, pluginDict: null, pluginTs: null } },
  { label: "ancien format : les cinq types", raw: { mediaSegments: { Items: [
    { Type: "Recap", StartTicks: 0, EndTicks: ticks(20_000) }, { Type: "Intro", StartTicks: ticks(20_000), EndTicks: ticks(110_000) },
    { Type: "Outro", StartTicks: ticks(1_320_000), EndTicks: ticks(1_440_000) }, { Type: "Preview", StartTicks: ticks(1_400_000), EndTicks: ticks(1_440_000) },
    { Type: "Commercial", StartTicks: ticks(600_000), EndTicks: ticks(630_000) },
  ] } } },
  { label: "ancien format : greffon, dictionnaire", raw: { mediaSegments: null, pluginDict: { Introduction: { Start: 5, End: 95 }, Credits: { start: 1_310.5, end: 1_440 } }, pluginTs: null } },
  { label: "ancien format : greffon, propriétés", raw: { pluginTs: { Introduction: { Start: 12, End: 80 }, Credits: { Start: 1_300, End: 1_439.5 } } } },
  { label: "ancien format muet", raw: { mediaSegments: null, pluginDict: null, pluginTs: null } },
  { label: "ancien format : liste native vide", raw: { mediaSegments: { Items: [] }, pluginDict: { Introduction: { Start: 5, End: 95 } } } },
  { label: "objet vide", raw: {} },
  { label: "un tableau", raw: [CONTRACT] },
  { label: "un texte", raw: "segments" },
  { label: "un nombre", raw: 5 },
];
const ITEMS: Array<{ label: string; item?: Json }> = [
  { label: "épisode à chapitres nommés", item: { RunTimeTicks: ticks(1_440_000), Chapters: [{ Name: "Épisode", StartPositionTicks: 0 }, { Name: "Générique de fin", StartPositionTicks: ticks(1_300_000) }] } },
  { label: "DTO absent" },
  { label: "sans durée", item: { RunTimeTicks: 0, Chapters: [{ Name: "Opening", StartPositionTicks: ticks(30_000) }, { Name: "Part A", StartPositionTicks: ticks(120_000) }] } },
  { label: "sans chapitres", item: { RunTimeTicks: ticks(1_440_000) + 4_999, Chapters: null } },
  { label: "chapitres sans nom", item: { RunTimeTicks: 14_400_000_001, Chapters: [{ StartPositionTicks: 0 }, { Name: null, StartPositionTicks: ticks(700_000) }, { Name: "Credits", StartPositionTicks: ticks(1_380_000) }] } },
  { label: "durée négative", item: { RunTimeTicks: -5 } },
];

const INPUTS: Array<{ name: string; input: { raw?: unknown; itemId: string; item?: Json } }> = [];
for (const { label, raw } of RAWS) for (const { label: itemLabel, item } of ITEMS) {
  const input: { raw?: unknown; itemId: string; item?: Json } = { itemId: "ep-1" };
  if (raw !== undefined) input.raw = raw;
  if (item !== undefined) input.item = item;
  INPUTS.push({ name: `${label} — ${itemLabel}`, input });
}

describe("relecture de segments.json — parité", () => {
  parityCases("offline/localPlayback.localSegments.cases.json", INPUTS, (input) =>
    exact(resolveLocalSegmentsPayload(input.raw, input.itemId, input.item as Pick<MediaItem, "RunTimeTicks" | "Chapters"> | undefined)));
});
