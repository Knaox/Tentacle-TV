/** CE QU'ON SAIT de Ma liste, du favori et du « vu » d'un titre. PUR. Absent veut dire « pas encore su », jamais « non ». */
import type { LibraryFicheView } from "@tentacle-tv/core/generated/LibraryFicheView";
import type { TitleSheetView } from "@tentacle-tv/core/generated/TitleSheetView";
import type { UserDataToggle } from "@tentacle-tv/core/generated/UserDataToggle";

export interface TitleStates { watchlist?: boolean; favorite?: boolean; played?: boolean }

/** Ce que la réponse dit de chaque bascule. */
export const statesOf = (view: TitleSheetView): Required<TitleStates> => ({ watchlist: view.watchlist, favorite: view.favorite, played: view.watched });

/** Ce que la fiche sait déjà d'elle-même. D'un épisode, seul « vu » : sa liste et son favori sont ceux de sa série. */
export function statesOfFiche({ kind, userData }: Pick<LibraryFicheView, "kind" | "userData">): TitleStates {
  const { watchlist, favorite, played } = userData;
  return kind === "Episode" ? { played } : { watchlist, favorite, played };
}

/** Un geste voulu avant la réponse : s'écrit-il encore, une fois l'état connu ? Déjà là, il n'y touche pas. */
export const changes = (view: TitleSheetView, toggle: UserDataToggle, on: boolean): boolean => statesOf(view)[toggle] !== on;
