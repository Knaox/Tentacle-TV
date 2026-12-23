/**
 * Parité du tableau de bord d'administration avec le cœur Rust
 * (`core/crates/tentacle-core/src/admin/attention/`) : les mêmes entrées, les
 * mêmes réponses — cas communs `core/parity/admin/`.
 *
 * Les entrées passent par JSON : une source absente est `undefined` (pas encore
 * répondu), `null` un échec — le cœur garde la même différence.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { SetupCheck, SetupCheckId, SetupLevel, SetupState } from "../jellyfinCompat/setupContract";
import type { LinkCheck } from "../serverLinks/serverLinksVerdict";
import { SERVER_CAPABILITY_KEYS, type ServerCapability } from "../serverCapabilities/serverCapabilities";
import { buildAdminAttention, type AttentionSources, type DatabaseMigrationAttention } from "./attentionModel";
import { jellyfinAdvice } from "./jellyfinAdvice";

type JsonSources = Omit<AttentionSources, "capabilities"> & { capabilities: string[] };

const done = (id: LinkCheck["id"]): LinkCheck => ({ id, state: "done", endpoints: [], notes: [] });
const link = (id: LinkCheck["id"], state: LinkCheck["state"], issues: Array<[string, string[]]>): LinkCheck => ({
  id, state, notes: [],
  endpoints: issues.map(([role, list]) => ({ role, url: "https://x.example", probe: null, tone: "warning", issues: list })) as LinkCheck["endpoints"],
});
const setup = (checks: Array<[SetupCheckId, SetupLevel, SetupState]>, restartPending = false) => ({
  restartPending, checks: checks.map(([id, level, state]) => ({ id, level, state })),
});
const ALL = [...SERVER_CAPABILITY_KEYS] as string[];
const NOT_APART = ALL.filter((key) => key !== "admin.segmentPlugins");
const VISIBLE = { publicUrl: false, tmdbKey: false, jellyfin: false, segmentPlugins: false, directPlay: false, removeMariadb: false };

const healthy: JsonSources = {
  jellyfin: { state: "connected" }, adminKey: "ok", databaseDown: false, tmdbConfigured: true,
  links: [done("publicUrl"), done("directPlay")],
  jellyfinSetup: setup([["trickplay", "recommended", "done"]]),
  jellyfinVersion: "compatible", serverUpdate: "up-to-date", refusedExtensions: [], capabilities: ALL, dismissed: VISIBLE,
};
const busySetup = setup([
  ["trickplay", "recommended", "todo"], ["metadataTmdb", "essential", "todo"], ["hardwareAcceleration", "optional", "todo"],
  ["segmentsProvider", "recommended", "todo"], ["realtimeMonitor", "recommended", "pending-restart"], ["chapterImages", "optional", "pending-restart"],
]);
const migration = (over: Partial<DatabaseMigrationAttention> = {}): DatabaseMigrationAttention => ({
  legacy: "migrated", sourceConfigured: true, sourceChanged: null, cacheDone: true, removal: "official-stack", ...over,
});

const variants: Array<[string, Partial<JsonSources>]> = [
  ["tout va bien", {}],
  ["liens pas encore lus", { links: undefined }],
  ["liens en échec", { links: null }],
  ["HTTP seulement", { links: [link("publicUrl", "attention", [["tentacle", ["not-https"]]]), done("directPlay")] }],
  ["plusieurs soucis : le plus grave titre", { links: [link("publicUrl", "attention", [["tentacle", ["not-https", "cors-missing"]], ["jellyfin", ["internal-host"]]])] }],
  ["souci inconnu : à vérifier", { links: [link("publicUrl", "attention", [["tentacle", []]])] }],
  ["lien manquant, lecture directe coupée", { links: [link("publicUrl", "todo", []), link("directPlay", "todo", [["jellyfin", ["not-public"]]])] }],
  ["masquée", { links: [link("publicUrl", "todo", [])], dismissed: { ...VISIBLE, publicUrl: true } }],
  ["masquage pas lu", { tmdbConfigured: false, dismissed: {} }],
  ["masquage à moitié lu", { tmdbConfigured: false, links: [link("publicUrl", "todo", [])], dismissed: { tmdbKey: true } }],
  ["clé absente", { jellyfin: { state: "not-configured", missing: ["key"] }, adminKey: "missing", jellyfinSetup: busySetup, tmdbConfigured: false }],
  ["adresse absente", { jellyfin: { state: "not-configured", missing: ["url"] } }],
  ["les deux absents", { jellyfin: { state: "not-configured", missing: ["url", "key"] } }],
  ["injoignable", { jellyfin: { state: "unreachable" }, jellyfinSetup: busySetup }],
  ["redémarre", { jellyfin: { state: "unreachable", health: "restarting" } }],
  ["démarre", { jellyfin: { state: "unreachable", health: "starting" } }],
  ["s'arrête", { jellyfin: { state: "unreachable", health: "shutting-down" } }],
  ["arrêté", { jellyfin: { state: "unreachable", health: "down" } }],
  ["clé révoquée (lien)", { jellyfin: { state: "rejected", reason: "revoked" }, jellyfinVersion: "incompatible" }],
  ["clé sans droits (vérifiée à part)", { adminKey: "no-rights", jellyfinSetup: busySetup }],
  ["clé révoquée (vérifiée à part)", { adminKey: "revoked" }],
  ["Jellyfin pas lu", { jellyfin: undefined }],
  ["Jellyfin en échec", { jellyfin: null, jellyfinSetup: busySetup }],
  ["base en panne", { databaseDown: true }],
  ["version incompatible", { jellyfinVersion: "incompatible" }],
  ["version partielle", { jellyfinVersion: "partial" }],
  ["mise à jour obligatoire", { serverUpdate: "mandatory" }],
  ["mise à jour obligatoire, Store", { serverUpdate: "mandatory", serverUpdateChannel: "microsoft-store" }],
  ["extensions refusées", { refusedExtensions: ["Vigie 1.24.1", "Sillon 0.1.0"] }],
  ["extensions inconnues", { refusedExtensions: null }],
  ["réglages à faire, passages à part", { jellyfinSetup: busySetup }],
  ["réglages à faire, passages ici (serveur d'avant)", { jellyfinSetup: busySetup, capabilities: NOT_APART }],
  ["redémarrage annoncé seul", { jellyfinSetup: setup([["trickplay", "recommended", "done"]], true) }],
  ["passages qui attendent le redémarrage", { jellyfinSetup: setup([["segmentsProvider", "recommended", "pending-restart"]]) }],
  ["passages qui attendent, serveur d'avant", { jellyfinSetup: setup([["segmentsProvider", "recommended", "pending-restart"]]), capabilities: NOT_APART }],
  ["réglages pas lus", { jellyfinSetup: undefined }],
  ["tout masqué", { jellyfinSetup: busySetup, tmdbConfigured: false, links: [link("publicUrl", "todo", [])], dismissed: { ...VISIBLE, jellyfin: true, tmdbKey: true, publicUrl: true, segmentPlugins: true } }],
  ["migration finie : retirer MariaDB", { databaseMigration: migration() }],
  ["migration finie, cache en cours", { databaseMigration: migration({ cacheDone: false }) }],
  ["migration finie, source retirée", { databaseMigration: migration({ sourceConfigured: false }) }],
  ["source changée", { databaseMigration: migration({ sourceChanged: "data" }) }],
  ["jamais migrée", { databaseMigration: migration({ legacy: "never_migrated", sourceChanged: "identity" }) }],
  ["migration pas lue", { databaseMigration: undefined }],
  ["migration en échec", { databaseMigration: null }],
  ["migration retirer, masquage pas lu", { databaseMigration: migration({ removal: "external" }), dismissed: { ...VISIBLE, removeMariadb: undefined } }],
  ["tout cassé ensemble", {
    jellyfin: { state: "unreachable", health: "restarting" }, databaseDown: true, serverUpdate: "mandatory", refusedExtensions: ["Vigie"],
    tmdbConfigured: false, databaseMigration: migration({ legacy: "never_migrated" }),
  }],
];

/** `undefined` disparaît en JSON : c'est ce qui traverse la porte. */
const asJson = (value: JsonSources): JsonSources => JSON.parse(JSON.stringify(value)) as JsonSources;

const INPUTS: ParityInput<JsonSources>[] = variants.map(([name, over]) => ({ name, input: asJson({ ...healthy, ...over }) }));

function check(id: SetupCheckId, state: SetupState, extra: Partial<SetupCheck> = {}, level: SetupLevel = "recommended"): SetupCheck {
  return { id, level, state, libraries: null, current: null, missingTmdb: null, plugins: null, task: null, trailers: null, action: null, dashboardPath: "/web/", ...extra };
}
const plugin = (name: string, state: "active" | "restart" | "disabled" | "missing") => ({ name, state, official: false, homepage: null, repositoryUrl: null });
const libs = [{ id: "a", name: "Films", enabled: true }, { id: "b", name: "Séries", enabled: false }];
const fresh: SetupCheck[] = [
  check("metadataTmdb", "todo", {}, "essential"), check("metadataLanguage", "todo", { action: "setMetadataLanguage" }), check("trailers", "todo"),
  check("trickplay", "todo", { action: "enableTrickplay", libraries: libs }),
  check("segmentsProvider", "todo", { plugins: [plugin("Intro Skipper", "active"), plugin("TheIntroDB", "missing"), plugin("SkipMe.db", "disabled"), plugin("X", "restart")] }),
  check("realtimeMonitor", "todo", { action: "enableRealtimeMonitor", libraries: [{ id: "a", name: "Films", enabled: false }] }),
  check("libraryUpdateDelay", "todo", { action: "shortenLibraryUpdateDelay", current: "30 s" }),
  check("hardwareAcceleration", "todo", {}, "optional"), check("hevcEncoding", "todo", { action: "enableHevcEncoding", current: "off" }),
];
const settled = fresh.map((c) => ({ ...c, state: "done" as SetupState }));
const ADVICE: ParityInput<{ checks: SetupCheck[]; locale: { language: string; country: string } }>[] = [
  { name: "rien de fait", input: { checks: fresh, locale: { language: "fr", country: "FR" } } },
  { name: "tout fait", input: { checks: settled, locale: { language: "fr", country: "FR" } } },
  { name: "langue réglée autrement", input: { checks: [check("metadataLanguage", "done", { current: "en · US" })], locale: { language: "fr", country: "FR" } } },
  { name: "langue réglée pareil", input: { checks: [check("metadataLanguage", "done", { current: "fr · FR" })], locale: { language: "fr", country: "FR" } } },
  { name: "langue à faire, rien en place", input: { checks: [check("metadataLanguage", "todo")], locale: { language: "en", country: "US" } } },
  { name: "langue facultative", input: { checks: [check("metadataLanguage", "todo", {}, "optional")], locale: { language: "de", country: "DE" } } },
  { name: "geste qui n'est pas sûr", input: { checks: [check("trickplay", "todo", { action: "generateTrickplay" })], locale: { language: "fr", country: "FR" } } },
  { name: "sans geste", input: { checks: [check("hevcEncoding", "todo")], locale: { language: "fr", country: "FR" } } },
  { name: "passages qui attendent", input: { checks: [check("segmentsProvider", "pending-restart", { plugins: [plugin("A", "restart")] })], locale: { language: "fr", country: "FR" } } },
  { name: "passages sans liste", input: { checks: [check("segmentsProvider", "todo")], locale: { language: "fr", country: "FR" } } },
  { name: "hevc sans valeur", input: { checks: [check("hevcEncoding", "todo", { action: "enableHevcEncoding" })], locale: { language: "fr", country: "FR" } } },
  { name: "doublon : le premier compte", input: { checks: [check("trickplay", "done"), check("trickplay", "todo", { action: "enableTrickplay" })], locale: { language: "fr", country: "FR" } } },
];

describe("tableau de bord d'administration — parité", () => {
  parityCases("admin/attention.cases.json", INPUTS, (input) =>
    buildAdminAttention({ ...input, capabilities: new Set(input.capabilities as ServerCapability[]) } as AttentionSources));
  parityCases("admin/jellyfinAdvice.cases.json", ADVICE, (input) => jellyfinAdvice(input.checks, input.locale));
});
