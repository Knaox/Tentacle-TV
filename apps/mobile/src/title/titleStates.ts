/** CE QU'ON SAIT de Ma liste, du favori et du « vu » d'un titre. PUR. `null` veut dire « pas encore su », jamais « non ». */
import type { TitleSheetView } from "@tentacle-tv/core/generated/TitleSheetView";
import type { UserDataToggle } from "@tentacle-tv/core/generated/UserDataToggle";

/** Ce que la réponse dit de chaque bascule. */
export const statesOf = (view: TitleSheetView) => ({ watchlist: view.watchlist, favorite: view.favorite, played: view.watched });

/** Un geste voulu avant la réponse : s'écrit-il encore, une fois l'état connu ? Déjà là, il n'y touche pas. */
export const changes = (view: TitleSheetView, toggle: UserDataToggle, on: boolean): boolean => statesOf(view)[toggle] !== on;
