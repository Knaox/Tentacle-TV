/**
 * Parité de la vue de migration de la base du serveur avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/health/migration.rs`) : ce que
 * `/api/health` (`database`) ou un 503 du mode maintenance disent, rendu en vue.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { databaseMigrationOf, isMigrationMaintenance } from "./databaseMigrationView";

const BODIES: ParityInput<{ status: number; body: unknown }>[] = [
  { name: "rien", input: { status: 200, body: null } },
  { name: "sans database", input: { status: 200, body: { ok: true } } },
  { name: "base prête", input: { status: 200, body: { database: { state: "ready" } } } },
  { name: "migration, progression complète", input: { status: 200, body: { database: { state: "migrating", progress: { percent: 42.9, done: 3, total: 7, etaSeconds: 120 } } } } },
  { name: "migration, pourcentage hors bornes", input: { status: 200, body: { database: { state: "migrating", progress: { percent: 140, etaSeconds: -5 } } } } },
  { name: "migration, sans progression", input: { status: 200, body: { database: { state: "migrating" } } } },
  { name: "migration, durée inconnue", input: { status: 200, body: { database: { state: "migrating", progress: { percent: 3, etaSeconds: null } } } } },
  { name: "échec connu", input: { status: 200, body: { database: { state: "failed", reason: "disk_space", retryInSeconds: 30, progress: { percent: 80 } } } } },
  { name: "échec inconnu", input: { status: 200, body: { database: { state: "failed", reason: "planète" } } } },
  { name: "échec sans nouvel essai", input: { status: 200, body: { database: { state: "failed", reason: "source_missing", retryInSeconds: null } } } },
  { name: "503 du mode maintenance", input: { status: 503, body: { state: "migrating", progress: { percent: 12 } } } },
  { name: "503 ordinaire", input: { status: 503, body: { error: "x" } } },
  { name: "500 qui dit migrer", input: { status: 500, body: { state: "migrating" } } },
];

describe("migration de la base — parité", () => {
  parityCases("library/database-migration.cases.json", BODIES, ({ status, body }) => ({
    view: databaseMigrationOf(body),
    maintenance: isMigrationMaintenance(status, body),
  }));
});
