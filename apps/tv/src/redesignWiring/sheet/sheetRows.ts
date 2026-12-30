import { formatPosition } from "@tentacle-tv/shared";
import { sheetActionEntries, type SheetActionsInput } from "@tentacle-tv/tv-core";
import type { SheetActionModel } from "../../redesign/screens/sheet/ActionSheetView";
import { episodeMark } from "./sheetHeader";

type Translate = (key: string, options?: Record<string, unknown>) => string;

/** Ce que la lecture vise : l'épisode d'une série, la position d'une reprise. */
export interface SheetPlayTarget {
  episode?: { season: number | null; number: number | null } | null;
  positionTicks?: number | null;
}

export interface SheetRowsInput extends SheetActionsInput {
  play?: SheetPlayTarget | null;
}

/** Sous la lecture : « S1 · É3 », « à 3:10 », ou rien. */
export function playDetail(play: SheetPlayTarget | null | undefined, t: Translate): string | null {
  if (play?.episode) return episodeMark(t, play.episode.season, play.episode.number);
  return play?.positionTicks ? t("cards:sheet.resumeAt", { time: formatPosition(play.positionTicks) }) : null;
}

/**
 * Les gestes du volet, mis en mots : leur ORDRE et leur nom sont la règle de
 * tv-core (`cards/sheetActions`). Le branchement (`useSheetModel`) et le banc en
 * tirent les mêmes lignes.
 */
export function sheetRows(input: SheetRowsInput, t: Translate): SheetActionModel[] {
  return sheetActionEntries(input).map(({ kind, nameKey, labelKey, active }) => ({
    kind,
    name: t(nameKey),
    label: t(labelKey),
    active,
    detail: kind === "play" ? playDetail(input.play, t) : null,
  }));
}
