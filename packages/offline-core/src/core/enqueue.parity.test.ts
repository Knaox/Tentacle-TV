/**
 * Parité de la MISE EN FILE et de la LISTE avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/engine/{enqueue,listing,meta}.rs`).
 *
 * Chaque cas est un petit scénario rejoué des deux côtés sur une base en
 * mémoire : des lots mis en file, un titre marqué vu, du SQL brut entre deux.
 * Il rend ce que la page reçoit (la réponse de chaque lot, la liste et l'état
 * par titre, écrits en JSON : mêmes noms, même ordre) et ce que la base garde
 * (`files`, `claims`, `item_meta`, ligne à ligne) — c'est le fichier de
 * l'utilisateur, les deux moteurs doivent y écrire la même chose.
 */
import { describe } from "vitest";
import { openInMemory } from "../node/nodeDatabase";
import { enqueueBatch, mediaRelPath, neededBytesFor, normalizeEnqueueItem, type EnqueueItemInput } from "./enqueue";
import { listForUser, stateForItem } from "./listing";

import { parityCases } from "@tentacle-tv/core/parity";

type Step =
  | { op: "enqueue"; userId: string; items: EnqueueItemInput[]; freeBytes: number; nowMs: number; margin: number | null }
  | { op: "watch"; userId: string; itemId: string }
  | { op: "sql"; sql: string };

const GIB = 1024 * 1024 * 1024;
type Patch = Record<string, unknown>;
// Hors type volontairement : ce sont aussi les valeurs qu'un client fautif enverrait.
const item = (patch: Patch = {}): EnqueueItemInput =>
  ({ itemId: "item1", mediaSourceId: "ms1", variant: "original", containerExt: "mkv", kind: "movie", autoDeleteAfterWatch: false, ...patch }) as EnqueueItemInput;
const light = (patch: Patch = {}): EnqueueItemInput => item({ variant: "light", preset: "p720", containerExt: "mp4", ...patch });
const episode = (n: number, patch: Patch = {}): EnqueueItemInput =>
  item({ itemId: `ep${n}`, mediaSourceId: `src${n}`, kind: "episode", seriesId: "serie1", seasonId: "saison1", seriesName: "Une série", title: `Épisode ${n}`, indexNumber: n, parentIndexNumber: 2, expectedSize: 2 * GIB, ...patch });
const enq = (items: EnqueueItemInput[], extra: Patch = {}): Step =>
  ({ op: "enqueue", userId: "u", items, freeBytes: 100 * GIB, nowMs: 1_000, margin: null, ...extra }) as Step;
const watch = (itemId = "item1", userId = "u"): Step => ({ op: "watch", userId, itemId });
const sql = (text: string): Step => ({ op: "sql", sql: text });

const FULL = { preset: null, expectedSize: GIB, estimatedSize: null, seriesId: null, seasonId: null, libraryId: "lib-films", runtimeTicks: 72_000_000_000, title: "Un film", seriesName: null, indexNumber: null, parentIndexNumber: null, autoDeleteDelayMinutes: null, audioStreamIndex: null, burnSubtitleIndex: null, subtitles: null };
const SUBS = [{ index: 7, format: "srt", langTag: "fre" }, { index: 0, format: "vtt", langTag: "ENG-sdh" }, { index: 12, format: "ass", langTag: "../é \"x\"" }];
const INVALID: Patch[] = [
  { itemId: "" }, { itemId: "../evil" }, { itemId: "a".repeat(65) }, { itemId: "é" }, { itemId: "a b" }, { itemId: "a\n" }, { mediaSourceId: "ms/1" }, { mediaSourceId: "" },
  { containerExt: "" }, { containerExt: "MKV" }, { containerExt: "trop-long" }, { containerExt: "abcdef" }, { containerExt: "m.4" }, { preset: "P720" }, { preset: "" },
  { preset: "p10800" }, { variant: "bogus" }, { variant: "Original" }, { variant: "" }, { kind: "serie" }, { kind: "Movie" }, { kind: "" },
];

const SCENARIOS: Array<[string, Step[]]> = [
  ["le strict nécessaire", [enq([item()])]],
  ["tous les facultatifs à null", [enq([item(FULL)])]],
  ["un film complet", [enq([item({ ...FULL, title: "Été 😀 \"entre guillemets\" \\  ", expectedSize: 5 * GIB })])]],
  ["un épisode en Allégé, pistes et side-car", [enq([light({ kind: "episode", seriesId: "serie1", seasonId: "saison1", seriesName: "Une serie", indexNumber: 4, parentIndexNumber: 2, audioStreamIndex: 3, burnSubtitleIndex: 5, subtitles: [SUBS[0]] })])]],
  ...["p1080", "p720", "p480", "pmax", null, undefined].map((preset): [string, Step[]] => [`Allégé, palier ${String(preset)}`, [enq([light({ preset, expectedSize: null, estimatedSize: 700 })])]]),
  ["Allégé, taille exacte ET estimation", [enq([light({ expectedSize: 1_234, estimatedSize: 999 })])]],
  ["Original, taille exacte ET estimation", [enq([item({ expectedSize: 1_234, estimatedSize: 999 })])]],
  ["Original, estimation seule", [enq([item({ estimatedSize: 3 * GIB })])]],
  ["tailles nulles : zéro n'est pas absent", [enq([item({ expectedSize: GIB, estimatedSize: 0 }), light({ itemId: "item2", expectedSize: null, estimatedSize: 0 }), item({ itemId: "item3", expectedSize: 0 })], { freeBytes: 0 })]],
  ["pistes à zéro", [enq([light({ audioStreamIndex: 0, burnSubtitleIndex: 0 })])]],
  ["side-cars : aucun", [enq([item({ subtitles: [] })])]],
  ["side-cars : plusieurs", [enq([item({ subtitles: SUBS })])]],
  ["side-cars reposés puis retirés", [enq([item({ subtitles: SUBS })]), enq([item({ subtitles: null })], { nowMs: 2_000 })]],
  ...[undefined, null, 0, 45, -5].map((delay): [string, Step[]] => [`supprimer après visionnage, délai ${String(delay)}, pas encore vu`, [enq([item({ autoDeleteAfterWatch: true, autoDeleteDelayMinutes: delay })])]]),
  ...[undefined, 0, 45, -5].map((delay): [string, Step[]] => [`supprimer après visionnage, délai ${String(delay)}, déjà vu`, [enq([item()]), watch(), enq([item({ autoDeleteAfterWatch: true, autoDeleteDelayMinutes: delay })], { nowMs: 1_000_999 })]]),
  ["le délai changé REBASE, puis une remise en file sans la case ne coupe rien", [enq([item()]), watch(), enq([item({ autoDeleteAfterWatch: true, autoDeleteDelayMinutes: 30 })], { nowMs: 1_000_000 }), enq([item({ autoDeleteAfterWatch: true, autoDeleteDelayMinutes: 60 })], { nowMs: 9_000_000 }), enq([item({ autoDeleteDelayMinutes: 5 })], { nowMs: 9_500_000 })]],
  ["deux comptes sur le même média", [enq([item({ expectedSize: GIB })], { userId: "userA" }), enq([item({ expectedSize: GIB, autoDeleteAfterWatch: true, autoDeleteDelayMinutes: 10 })], { userId: "userB", nowMs: 2_000 })]],
  ...[7 * GIB, 8 * GIB, 8 * GIB + 1, 100 * GIB].map((freeBytes): [string, Step[]] => [`une saison de 6 Gio, ${freeBytes} octets libres`, [enq([1, 2, 3].map((n) => episode(n)), { freeBytes })]]),
  ...[0, 500 * 1024 * 1024, GIB, 2 * GIB].map((margin): [string, Step[]] => [`1 Gio demandé, 1,5 Gio libre, marge ${margin}`, [enq([item({ expectedSize: GIB })], { freeBytes: 1.5 * GIB, margin })]]),
  ["marge par défaut, juste assez", [enq([item({ expectedSize: GIB })], { freeBytes: 3 * GIB + 1 })]],
  ["marge par défaut, juste trop peu", [enq([item({ expectedSize: GIB })], { freeBytes: 3 * GIB })]],
  ["rien à trouver : accepté même sans place", [enq([item()], { freeBytes: 0 })]],
  ["le déjà promis compte : refusé", [enq([item({ expectedSize: 5 * GIB })]), enq([item({ itemId: "item2", expectedSize: 3 * GIB })], { freeBytes: 10 * GIB, nowMs: 2_000 })]],
  ["le déjà promis compte : accepté", [enq([item({ expectedSize: 5 * GIB })]), enq([item({ itemId: "item2", expectedSize: 3 * GIB })], { freeBytes: 11 * GIB, nowMs: 2_000 })]],
  ["un transfert entamé ne promet que son reste", [enq([item({ expectedSize: 5 * GIB })]), sql("UPDATE files SET status = 'paused', bytes_done = 4294967296"), enq([item({ itemId: "item2", expectedSize: 3 * GIB })], { freeBytes: 6 * GIB + 1, nowMs: 2_000 })]],
  ["un fichier déjà complet ne compte pas deux fois", [enq([item({ expectedSize: GIB })]), sql("UPDATE files SET status = 'complete', bytes_done = 1073741824"), enq([item({ expectedSize: GIB, title: "Autre titre" })], { freeBytes: 0, nowMs: 2_000 })]],
  ["un fichier annulé est réactivé, et compté", [enq([item({ expectedSize: GIB })]), sql("UPDATE files SET status = 'canceled', bytes_done = 42, error_code = 'x', paused_by_user = 1, retry_count = 3"), enq([item({ expectedSize: 2 * GIB })], { nowMs: 2_000 })]],
  ["un fichier annulé, sans place pour le reprendre", [enq([item({ expectedSize: GIB })]), sql("UPDATE files SET status = 'canceled'"), enq([item({ expectedSize: GIB })], { freeBytes: GIB, nowMs: 2_000 })]],
  ["un fichier en défaut : on s'y accroche", [enq([item({ expectedSize: GIB })]), sql("UPDATE files SET status = 'error', error_code = 'network'"), enq([item({ expectedSize: GIB })], { userId: "v", nowMs: 2_000 })]],
  ["la fiche garde ses titres et ses numéros, le reste suit", [enq([episode(1, { libraryId: "lib-1", runtimeTicks: 900 })]), enq([item({ itemId: "ep1", mediaSourceId: "src1", expectedSize: 2 * GIB, kind: "movie", seriesId: "serie2" })], { nowMs: 2_000 })]],
  ["le même titre deux fois dans le lot", [enq([item({ expectedSize: GIB }), item({ expectedSize: GIB, title: "Second" })])]],
  ["l'Original et l'Allégé du même titre", [enq([item({ expectedSize: GIB }), light({ estimatedSize: 700 }), light({ preset: "p480", estimatedSize: 300 })])]],
  ["des identifiants aux bornes", [enq([item({ itemId: "A".repeat(64), mediaSourceId: "0-9-a-Z", containerExt: "m2ts5", expectedSize: 1 }), light({ itemId: "0123456789abcdef0123456789abcdef", mediaSourceId: "fedcba98-7654-3210-fedc-ba9876543210", preset: "p0" })])]],
  ["un lot vide", [enq([])]],
  ["un lot vide après un lot accepté", [enq([item()]), enq([], { nowMs: 2_000 })]],
  ["un titre fautif en seconde place : rien n'entre", [enq([item(), item({ itemId: "../evil" })])]],
  ["un lot fautif après un lot accepté", [enq([item({ expectedSize: GIB })]), enq([item({ itemId: "item2", kind: "serie" })], { nowMs: 2_000 })]],
  ...INVALID.map((patch): [string, Step[]] => [`fautif ${JSON.stringify(patch).slice(0, 40)}`, [enq([item(patch)])]]),
];

/** Les lignes d'une table, colonne par colonne — ce que la base garde. */
function rows(db: ReturnType<typeof openInMemory>, query: string): string {
  return JSON.stringify(db.prepare(query).all().map((row) => Object.values(row)));
}

describe("mise en file et liste — parité", () => {
  parityCases("offline/engine.enqueueBatch.cases.json", SCENARIOS.map(([name, steps]) => ({ name, input: { steps } })), ({ steps }) => {
    const db = openInMemory();
    const users: string[] = [];
    const outcomes: string[] = [];
    let last: EnqueueItemInput[] = [];
    for (const step of steps) {
      if (step.op === "sql") db.exec(step.sql);
      else if (step.op === "watch") {
        db.prepare("INSERT INTO playback_state (jellyfin_user_id, item_id, position_ticks, played, updated_at) VALUES (?, ?, 0, 1, 1)").run(step.userId, step.itemId);
      } else {
        if (!users.includes(step.userId)) users.push(step.userId);
        last = step.items;
        const items = step.items.map(normalizeEnqueueItem);
        try {
          const outcome = step.margin === null ? enqueueBatch(db, step.userId, items, step.freeBytes, step.nowMs) : enqueueBatch(db, step.userId, items, step.freeBytes, step.nowMs, step.margin);
          outcomes.push(JSON.stringify(outcome));
        } catch (error) {
          outcomes.push(`refus:${(error as Error).message}`);
        }
      }
    }
    const normalized = last.map(normalizeEnqueueItem);
    return {
      outcomes,
      relPaths: normalized.map(mediaRelPath),
      neededAgain: neededBytesFor(db, normalized),
      lists: users.map((userId) => JSON.stringify(listForUser(db, userId))),
      states: users.map((userId) => JSON.stringify(last.map((entry) => stateForItem(db, userId, entry.itemId)))),
      files: rows(db, "SELECT id, item_id, media_source_id, variant, preset, rel_path, expected_size, bytes_done, status, error_code, created_at, updated_at, paused_by_user, audio_stream_index, burn_subtitle_index, subtitles_json, retry_count, next_retry_at, phase FROM files ORDER BY id"),
      claims: rows(db, "SELECT jellyfin_user_id, file_id, auto_delete_after_watch, created_at, auto_delete_delay_minutes, delete_scheduled_at FROM claims ORDER BY id"),
      meta: rows(db, "SELECT item_id, kind, series_id, season_id, library_id, runtime_ticks, title, series_name, index_number, parent_index_number, meta_version, created_at, updated_at FROM item_meta ORDER BY item_id"),
    };
  });
});
