/**
 * Octave (mobile) — L'ANCIENNE BASE des pages gardées (`tentacle_octave_cache.db`, jusqu'à la 1.50), rendue UNE fois au moteur, qui
 * la range chez lui (`core/…/freshness/pages_adopt.rs`) ; ensuite elle quitte l'appareil. Rien n'est jugé ici, ni perdu : elle
 * n'est effacée qu'une fois TOUTES ses lignes prises ; interrompue, la reprise recommence à la prochaine ouverture.
 */
import { askCore } from "@tentacle-tv/api-client";
import type { CoreDoor } from "@tentacle-tv/core";
import { File } from "expo-file-system";
import * as SQLite from "expo-sqlite";

const FORMER = "tentacle_octave_cache.db";
/** Ce qui passe la porte d'un coup : une base pleine en fait une vingtaine. */
const BATCH_CHARS = 1024 * 1024;

/** Sans l'ouvrir : l'ouvrir la créerait. */
function formerBase(): boolean {
  const folder = String(SQLite.defaultDatabaseDirectory);
  const uri = folder.startsWith("file://") ? folder : `file://${folder}`;
  try {
    return new File(uri, FORMER).exists;
  } catch {
    return false;
  }
}

export async function adoptFormerPages(door: CoreDoor): Promise<void> {
  if (!formerBase()) return;
  let base: SQLite.SQLiteDatabase | null = null;
  try {
    base = await SQLite.openDatabaseAsync(FORMER);
    let rows: string[] = [];
    let size = 0;
    const give = async (): Promise<void> => {
      const taken = rows.length === 0 || (await askCore(door, { domain: "freshness", type: "adoptPages", rows }, 30_000)).ok;
      if (!taken) throw new Error("octave: former pages refused");
      rows = [];
      size = 0;
    };
    for await (const { body } of base.getEachAsync<{ body: string }>("SELECT body FROM pages")) {
      rows.push(body);
      size += body.length;
      if (size >= BATCH_CHARS) await give();
    }
    await give();
    await base.closeAsync();
    await SQLite.deleteDatabaseAsync(FORMER);
  } catch {
    // Illisible, ou le moteur n'a pas répondu : elle attend la prochaine ouverture, et Octave s'ouvre sans elle.
    await base?.closeAsync().catch(() => undefined);
  }
}
