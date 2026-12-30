import { heroStripIndexOf, heroStripKey } from "../hero/heroStrip";

/**
 * Le focus suit un TITRE, jamais une place. Les clés d'une page en rangées sont
 * des places (`hero:2`, `nextUp:0`) ; ses listes, elles, changent d'ordre pendant
 * qu'on regarde : ce qu'on vient de lire remonte en tête, un épisode laisse la
 * place au suivant de sa série, un film terminé s'en va. Une place retenue
 * désigne alors un AUTRE titre, et OK le lit (recette du 30/12 : « Les Chevaliers
 * du ciel » essayé, « Orgueil et Préjugés » lancé).
 *
 * Trois endroits retiennent une place, et passent tous par ici :
 * - la page, au retour et depuis le rail (`keyNow`) ;
 * - une réclamation du focus, qui s'écrit sur ~200 ms (`aim` : relue à chaque
 *   écriture) ;
 * - la bande de la scène, qui montre son titre (`heldIndex`).
 *
 * Et deux silences de la plateforme : la vue du titre garde le focus en changeant
 * de place, sans aucun événement ; ou elle est déplacée, le perd, et le focus se
 * pose à côté — juste après le changement (`TITLE_SETTLE_MS`), ce n'est pas
 * l'utilisateur : il est rendu au titre.
 *
 * Module pur : l'heure est injectée ; qui réclame et quand est à l'intégration.
 */

export interface RowTitle {
  id: string;
  /** La série d'un épisode : l'épisode suivant en prend la suite. */
  group?: string;
}

export type TitleRows = ReadonlyMap<string, readonly RowTitle[]>;

/** Un focus posé ailleurs si tôt après un changement d'ordre n'est pas un geste. */
export const TITLE_SETTLE_MS = 250;

/** La bande de la scène, parmi les rangées de la page. */
export const STRIP_ROW = "hero";

const INDEXED = /^(.+):(\d+)$/;

interface Place {
  row: string;
  index: number;
}

function placeOf(key: string | null): Place | null {
  const tile = heroStripIndexOf(key);
  if (tile !== null) return { row: STRIP_ROW, index: tile };
  const found = key ? INDEXED.exec(key) : null;
  return found ? { row: found[1], index: Number(found[2]) } : null;
}

const keyAt = ({ row, index }: Place): string => (row === STRIP_ROW ? heroStripKey(index) : `${row}:${index}`);

/** Où est ce titre : lui-même, sinon la suite de sa série ; -1 : il est parti. */
function find(title: RowTitle, titles: readonly RowTitle[]): number {
  const same = titles.findIndex(({ id }) => id === title.id);
  return same >= 0 || !title.group ? same : titles.findIndex(({ group }) => group === title.group);
}

/** La place d'un titre retenu ; parti, celle qu'il avait, ramenée dans la liste. */
export function heldIndex(title: RowTitle | null, index: number, titles: readonly RowTitle[]): number {
  const at = title ? find(title, titles) : -1;
  return at >= 0 ? at : Math.max(0, Math.min(index, titles.length - 1));
}

export interface TitleFollow {
  /** Les listes de la page ont changé. Rend la nouvelle clé du titre retenu, s'il n'est plus où il était. */
  update(rows: TitleRows, now: number): string | null;
  /** Le focus se pose sur `key`, hors du rail. Rend la clé du titre retenu s'il en a été délogé. */
  focus(key: string, now: number): string | null;
  /** Ce que désigne MAINTENANT une clé retenue plus tôt. */
  keyNow(key: string | null): string | null;
  /** La clé à viser pour le titre qui est sur `key`, relue à chaque appel. */
  aim(key: string): () => string;
  /** Le titre qui est sur `key` ; `null` : ce n'est pas une carte de la page. */
  titleOn(key: string): RowTitle | null;
  /** `key` est-elle dans la rangée du titre retenu ? Ailleurs, on ne lui reprend pas le focus. */
  owns(key: string | null): boolean;
}

export function createTitleFollow(): TitleFollow {
  let rows: TitleRows = new Map();
  let held: (Place & { title: RowTitle }) | null = null;
  let movedAt: number | null = null;

  const titleOn = (place: Place | null): RowTitle | null => (place ? rows.get(place.row)?.[place.index] ?? null : null);

  return {
    update(next, now) {
      rows = next;
      const titles = held ? rows.get(held.row) : undefined;
      if (!held || !titles || titles.length === 0) return null;
      const index = heldIndex(held.title, held.index, titles);
      const title = titles[index];
      // Parti, il reste retenu : une liste relue trop tôt le rend parfois un instant plus tard.
      const kept = find(held.title, titles) >= 0 ? title : held.title;
      const moved = index !== held.index || title.id !== held.title.id;
      held = { row: held.row, index, title: kept };
      if (!moved) return null;
      movedAt = now;
      return keyAt(held);
    },
    focus(key, now) {
      const place = placeOf(key);
      const title = titleOn(place);
      if (!place || !title) {
        held = null;
        return null;
      }
      const settling = movedAt !== null && now - movedAt < TITLE_SETTLE_MS;
      if (held && settling && held.row === place.row && title.id !== held.title.id) {
        const titles = rows.get(place.row) ?? [];
        if (find(held.title, titles) >= 0) return keyAt(held);
      }
      held = { ...place, title };
      return null;
    },
    keyNow(key) {
      const place = placeOf(key);
      return held && place?.row === held.row ? keyAt(held) : key;
    },
    titleOn: (key) => titleOn(placeOf(key)),
    owns: (key) => held !== null && placeOf(key)?.row === held.row,
    aim(key) {
      const place = placeOf(key);
      const title = titleOn(place);
      if (!place || !title) return () => key;
      return () => {
        const titles = rows.get(place.row);
        return titles?.length ? keyAt({ row: place.row, index: heldIndex(title, place.index, titles) }) : key;
      };
    },
  };
}
