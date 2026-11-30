import { afterAll, describe, expect, it } from "vitest";
import {
  applyCoreMigrations,
  MIGRATIONS_TABLE,
  readCoreMigrations,
} from "../../src/services/database/migrator";
import { openSqlite } from "../../src/services/database/nodeSqlite";
import { tempDatabaseDir } from "./tempDatabase";

/**
 * La migration 0021 de la connexion rapide est arrivée du clone Tentacle-Coeur (vague 4J, J-8) APRÈS
 * avoir été appliquée en production par le serveur de preview construit depuis ce clone. Le migrateur
 * compare l'EMPREINTE de chaque fichier à celle enregistrée dans `core_migrations` : un octet de
 * différence et le serveur refuse de démarrer (`MigrationChecksumError`). L'empreinte est donc épinglée
 * ici, telle que le clone l'a publiée (commit cdd010fe9, jamais retouchée depuis).
 */
const PUBLISHED_0021 = "55e93ee685943407f008898ee97106d50d463d0b551bebf3e6ee3fb3a5c22487";
const ID_0021 = "0021_quick_connect_sessions";

const temp = tempDatabaseDir();
afterAll(() => temp.cleanup());

function recorded(path: string): Map<string, string> {
  const db = openSqlite(path, { readOnly: true });
  try {
    const rows = db.prepare(`SELECT "id", "checksum" FROM "${MIGRATIONS_TABLE}"`).all() as Array<{ id: string; checksum: string }>;
    return new Map(rows.map((row) => [row.id, row.checksum]));
  } finally {
    db.close();
  }
}

describe("migration 0021 de la connexion rapide", () => {
  it("garde l'empreinte publiée par le clone (celle que la production a enregistrée)", () => {
    const found = readCoreMigrations().find((migration) => migration.id === ID_0021);
    expect(found?.checksum).toBe(PUBLISHED_0021);
  });

  it("une base de production qui l'a déjà appliquée : rien de réappliqué, rien d'inconnu", () => {
    const path = temp.use();
    // La base telle que le serveur de preview (clone) l'a laissée : 0001 → 0021, empreinte publiée.
    applyCoreMigrations(path);
    expect(recorded(path).get(ID_0021)).toBe(PUBLISHED_0021);
    expect(applyCoreMigrations(path)).toEqual({ applied: [], unknown: [] });
  });

  it("une base d'un serveur 1.50.0 sans elle : seule 0021 s'applique, et crée sa table", () => {
    const path = temp.use();
    const before = readCoreMigrations().filter((migration) => migration.id !== ID_0021);
    applyCoreMigrations(path, before);
    expect(applyCoreMigrations(path)).toEqual({ applied: [ID_0021], unknown: [] });
    const db = openSqlite(path, { readOnly: true });
    try {
      const table = db.prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'quick_connect_sessions'").get();
      expect(table).toBeTruthy();
    } finally {
      db.close();
    }
  });
});
