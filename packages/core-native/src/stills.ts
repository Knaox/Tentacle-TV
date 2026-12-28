/**
 * L'INSTANT QUITTÉ d'un film : une case d'une planche de vignettes, découpée en natif et gardée en petit (`TentacleStill`).
 * La planche entière n'est lue qu'une fois et n'entre jamais dans une image de l'écran : elle pèserait 23 Mo par carte.
 */
import { requireOptionalNativeModule } from "expo";

/** Une case d'une planche : ce que le moteur rend (`CardResumeFrame`). */
export interface SheetCell {
  url: string;
  columns: number;
  rows: number;
  col: number;
  row: number;
}

interface TentacleStillNative {
  knownStill?(name: string): string | null;
  cutStill?(url: string, name: string, cell: number[]): Promise<string | null>;
}

let native: TentacleStillNative | null | undefined;
const module = () => (native ??= requireOptionalNativeModule<TentacleStillNative>("TentaclePixels"));

/** Le nom d'une case : sa planche, sans serveur ni jeton, et sa place. Le même film par une autre adresse a la même case. */
export function stillName({ url, col, row }: SheetCell): string {
  const path = url.split(/[?#]/)[0].toLowerCase();
  const from = Math.max(path.lastIndexOf("/videos/"), path.lastIndexOf("/items/"));
  const sheet = (from < 0 ? path : path.slice(from + 1)).replace(/\.jpg$/, "").replace(/[^a-z0-9]+/g, "-").slice(-140);
  // `-v2` : les cases d'avant gardaient les bandes noires du film.
  return `${sheet}_${col}-${row}-v2`;
}

/** L'image déjà découpée (`file://…`), lue tout de suite ; `null` : pas encore, ou un binaire construit avant cette fonction. */
export function knownStill(cell: SheetCell): string | null {
  try {
    return module()?.knownStill?.(stillName(cell)) ?? null;
  } catch {
    return null;
  }
}

/** Lit la planche et découpe la case ; `null` : la planche ne vient pas. */
export async function cutStill(cell: SheetCell): Promise<string | null> {
  try {
    return (await module()?.cutStill?.(cell.url, stillName(cell), [cell.columns, cell.rows, cell.col, cell.row])) ?? null;
  } catch {
    return null;
  }
}
