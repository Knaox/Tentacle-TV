import { textWidth } from "../../text/titleFit";
import { DETAIL_WIDTH } from "./detailLayout";
import type { CreditModel, CreditsModel } from "./detailTypes";

/**
 * Le générique mis en LIGNES, comme sur une affiche (artefact « Mue TV »,
 * `bill`) : qui signe le titre ; « avec » trois noms, puis les autres dessous,
 * alignés ; la musique. Chaque ligne prend les noms qui tiennent dans la
 * largeur, jamais un nom coupé ; ce qui dépasse le nombre de lignes offert ne
 * s'écrit pas — la musique garde la sienne. PUR.
 */

/** Les cotes de `.bill` : le métier, puis chaque nom dans sa boîte. */
export const CREDIT = { label: 130, labelGap: 22, labelSize: 32, name: 56, pad: 16, pull: 8, gap: 16 } as const;

/** Les noms de la première ligne de la distribution. */
const LEAD_NAMES = 3;

export interface CreditLine {
  groups: CreditModel[];
}

/** Ce qu'un nom prend sur sa ligne : sa boîte, et l'écart jusqu'au suivant. */
const nameWidth = (name: string) => textWidth(name, "mid") * CREDIT.name + 2 * CREDIT.pad - CREDIT.pull + CREDIT.gap;
const LABEL_WIDTH = CREDIT.label + CREDIT.labelGap;

/** Les premiers noms qui tiennent dans la place, au moins un. */
function fitting(names: readonly string[], room: number, max: number): string[] {
  const kept: string[] = [];
  let used = 0;
  for (const name of names) {
    used += nameWidth(name);
    if (kept.length >= max || (kept.length > 0 && used > room)) break;
    kept.push(name);
  }
  return kept;
}

function castLines(cast: CreditModel, lines: number): CreditLine[] {
  const out: CreditLine[] = [];
  let rest = cast.names;
  while (rest.length > 0 && out.length < lines) {
    const names = fitting(rest, DETAIL_WIDTH - LABEL_WIDTH, out.length === 0 ? LEAD_NAMES : Number.POSITIVE_INFINITY);
    out.push({ groups: [{ label: out.length === 0 ? cast.label : "", names }] });
    rest = rest.slice(names.length);
  }
  return out;
}

/** Une seule ligne pour ce qui signe le titre : chaque métier garde la place d'un nom au moins. */
function byLine(groups: readonly CreditModel[]): CreditLine | null {
  const signed = groups.filter((group) => group.names.length > 0);
  if (signed.length === 0) return null;
  let room = DETAIL_WIDTH;
  const kept: CreditModel[] = [];
  for (const group of signed) {
    room -= LABEL_WIDTH;
    if (kept.length > 0 && nameWidth(group.names[0]) > room) break;
    const names = fitting(group.names, room, Number.POSITIVE_INFINITY);
    room -= names.reduce((sum, name) => sum + nameWidth(name), 0);
    kept.push({ label: group.label, names });
  }
  return { groups: kept };
}

export function creditLines({ by, cast, music }: CreditsModel, max: number): CreditLine[] {
  const first = byLine(by);
  const last = music && music.names.length > 0 ? byLine([music]) : null;
  const room = max - (first ? 1 : 0) - (last ? 1 : 0);
  return [...(first ? [first] : []), ...(cast ? castLines(cast, room) : []), ...(last ? [last] : [])].slice(0, max);
}
