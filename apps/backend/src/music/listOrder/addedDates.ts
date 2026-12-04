/**
 * Octave — les dates d'entrée d'une liste, gardées dans `music_list_added`
 * (règle : `addedPlan.ts`). `liked:<userId>` ou `playlist2:<playlistId>`.
 *
 * `playlist:<id>` (avant le 27/10) datait « maintenant » chaque arrivée posée
 * par l'extension à la place de son attente : ces dates ne se distinguent
 * plus d'un vrai ajout. La portée `playlist2:` repart donc d'une estimation
 * (l'ordre de la playlist, celui des ajouts) et efface l'ancienne à sa
 * première lecture.
 */

import { getPrisma } from "../../services/db";
import { listAlias } from "../contract/musicListOrder";
import { rowsByIds } from "../index/indexQueries";
import { planAddedDates, type AddedPlanOptions } from "./addedPlan";
import { leadingAfter, planArrivalDates } from "./arrivalPlan";

/** Les entrées de tête relues pour placer une arrivée demandée en tête : au-delà, des centaines d'ajouts en tête depuis. */
const HEAD_READ = 500;

export function likedScope(userId: string): string {
  return `liked:${userId.replace(/-/g, "").toLowerCase()}`;
}

export function playlistScope(playlistId: string): string {
  return `playlist2:${playlistId.replace(/-/g, "").toLowerCase()}`;
}

/** La portée d'avant le 27/10, effacée à la première lecture de la nouvelle. */
export function legacyPlaylistScope(playlistId: string): string {
  return `playlist:${playlistId.replace(/-/g, "").toLowerCase()}`;
}

export interface AddedDatesOptions extends AddedPlanOptions {
  /** Une portée d'avant, à effacer quand celle-ci est lue pour la première fois. */
  legacyScope?: string;
}

/** Lignes par INSERT (3 variables chacune : loin de la limite de SQLite). */
const UPSERT_CHUNK = 300;

/**
 * Les dates à garder, en INSERT groupés (lot « pg », 10/11 : 9 000 `upsert` un à un prenaient 2,3 s à la première
 * lecture d'une playlist importée). Une date du rang dans la source fait foi (`replace`) ; toute autre ne remplace
 * jamais une date déjà gardée. Les dates se lient en `Date` : le moteur les écrit en INTEGER ms.
 */
function groupedUpserts(scope: string, rows: readonly { itemId: string; addedAt: number; replace?: boolean }[]) {
  const prisma = getPrisma();
  const out: ReturnType<typeof prisma.$executeRawUnsafe>[] = [];
  for (const replace of [true, false]) {
    const part = rows.filter((r) => (r.replace === true) === replace);
    for (let i = 0; i < part.length; i += UPSERT_CHUNK) {
      const chunk = part.slice(i, i + UPSERT_CHUNK);
      out.push(
        prisma.$executeRawUnsafe(
          `INSERT INTO "music_list_added" ("scope", "itemId", "addedAt") VALUES ${chunk.map(() => "(?, ?, ?)").join(", ")}
           ON CONFLICT ("scope", "itemId") DO ${replace ? `UPDATE SET "addedAt" = excluded."addedAt"` : "NOTHING"}`,
          ...chunk.flatMap((r) => [scope, r.itemId, new Date(r.addedAt)]),
        ),
      );
    }
  }
  return out;
}

/** Les dates d'entrée des titres de `ids` (relevées, estimées à la première lecture), la table tenue à jour. */
export async function addedDatesFor(
  scope: string,
  ids: readonly string[],
  estimate: (itemId: string, index: number) => number | null = () => null,
  options: AddedDatesOptions = {},
): Promise<Map<string, number>> {
  const prisma = getPrisma();
  const rows = await prisma.musicListAdded.findMany({ where: { scope }, select: { itemId: true, addedAt: true } });
  const known = new Map(rows.map((r) => [r.itemId, r.addedAt.getTime()]));
  const plan = planAddedDates(known, ids, Date.now(), estimate, options);
  const legacy = rows.length === 0 && plan.insert.length > 0 ? options.legacyScope : undefined;
  if (plan.insert.length > 0 || plan.remove.length > 0) {
    try {
      await prisma.$transaction([
        ...(legacy ? [prisma.musicListAdded.deleteMany({ where: { scope: legacy } })] : []),
        ...(plan.remove.length > 0 ? [prisma.musicListAdded.deleteMany({ where: { scope, itemId: { in: plan.remove } } })] : []),
        ...groupedUpserts(scope, plan.insert),
      ]);
    } catch (error) {
      // Une écriture concurrente (deux lectures à la fois) : la date relevée reste juste pour cette réponse.
      console.warn("[music] dates d'entrée non gardées :", (error as Error).message);
    }
  }
  return plan.dates;
}

/** Où se pose un ajout demandé EN TÊTE à `at` qui arrive maintenant : sous les entrées de tête datées après lui. */
export async function topPlaceAt(playlistId: string, before: readonly string[], at: number): Promise<number> {
  const head = before.slice(0, HEAD_READ);
  const rows = await getPrisma().musicListAdded.findMany({ where: { scope: playlistScope(playlistId), itemId: { in: [...head] } }, select: { itemId: true, addedAt: true } });
  return leadingAfter(head, new Map(rows.map((r) => [r.itemId, r.addedAt.getTime()])), at);
}

/** Toutes les dates d'une liste oubliées : la prochaine lecture repart de son ordre (la réparation d'une playlist). */
export async function forgetAddedDates(scope: string): Promise<void> {
  await getPrisma().musicListAdded.deleteMany({ where: { scope } });
}

/** Un like posé par Octave : daté tout de suite (exact, sans attendre la prochaine lecture). */
export async function noteLiked(userId: string, itemId: string, favorite: boolean): Promise<void> {
  const scope = likedScope(userId);
  const id = itemId.replace(/-/g, "").toLowerCase();
  const prisma = getPrisma();
  try {
    if (!favorite) await prisma.musicListAdded.deleteMany({ where: { scope, itemId: id } });
    // Une liste jamais lue n'est pas datée ici : sa première lecture l'estime en entier.
    else if ((await prisma.musicListAdded.count({ where: { scope } })) > 0)
      await prisma.musicListAdded.upsert({ where: { scope_itemId: { scope, itemId: id } }, create: { scope, itemId: id, addedAt: new Date() }, update: {} });
  } catch (error) {
    console.warn("[music] date du like non gardée :", (error as Error).message);
  }
}

/**
 * Des éléments POSÉS dans une playlist, datés tout de suite (`arrivalPlan.ts`) : par l'extension (une arrivée, un
 * fichier remplacé — par leur place, l'élément qu'ils remplacent, ou la date de la demande `addedAt`), ou par
 * l'utilisateur (`addedAt` = maintenant : un ajout en TÊTE n'est pas une arrivée posée à sa place). Une playlist
 * jamais datée l'est d'abord d'après son ordre d'avant l'insertion (sinon sa première lecture estimerait le titre
 * posé en tête comme le plus ancien).
 */
export async function noteArrival(playlistId: string, before: readonly string[], inserted: readonly string[], at: number, addedAt?: number): Promise<void> {
  const scope = playlistScope(playlistId);
  try {
    const prisma = getPrisma();
    const rows = await prisma.musicListAdded.findMany({ where: { scope }, select: { itemId: true, addedAt: true } });
    let known = new Map(rows.map((r) => [r.itemId, r.addedAt.getTime()]));
    const when = addedAt === undefined ? undefined : Math.min(addedAt, Date.now());
    if (known.size === 0) {
      if (when === undefined || before.length === 0) return;
      // Les entrées d'avant sont estimées AVANT l'arrivée, jamais après elle : l'horloge a avancé depuis `addedAt`.
      known = await addedDatesFor(scope, before, (_id, index) => when - (before.length - index), { ordered: true, legacyScope: legacyPlaylistScope(playlistId) });
    }
    const index = await rowsByIds([...new Set([...before, ...inserted])]);
    const identity = (id: string): string | null => {
      const row = index.get(id);
      return row ? listAlias(row.recordingMbid, row.name, row.artists[0]?.name ?? row.albumArtist ?? "") : null;
    };
    const dates = planArrivalDates({ known, before, inserted, at, identity, addedAt: when });
    if (dates.size === 0) return;
    await prisma.$transaction(
      [...dates].map(([itemId, date]) =>
        prisma.musicListAdded.upsert({ where: { scope_itemId: { scope, itemId } }, create: { scope, itemId, addedAt: new Date(date) }, update: {} }),
      ),
    );
  } catch (error) {
    console.warn("[music] date d'une arrivée non gardée :", (error as Error).message);
  }
}
