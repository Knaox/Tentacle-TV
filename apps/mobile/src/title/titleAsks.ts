/** Des cartes du moteur vers la feuille : chaque rangée passe la sienne, aucune ne fabrique de faux titre. */
import type { CardModel } from "@tentacle-tv/core/generated/CardModel";
import type { DiscoveryRecoCard } from "@tentacle-tv/core/generated/DiscoveryRecoCard";
import type { LibraryFicheCard } from "@tentacle-tv/core/generated/LibraryFicheCard";
import type { AbsentTitle, LibraryTitle } from "./titleSheetStore";

type Extra = Pick<LibraryTitle, "why" | "onDismiss" | "onClosed" | "note" | "play" | "open">;

/** L'affiche d'un épisode porte le visage de sa série : c'est son nom que la feuille dit. */
export function titleOfCard({ item, posterUrl }: Pick<CardModel, "item" | "posterUrl">, extra: Extra = {}): LibraryTitle {
  const episode = item.Type === "Episode" && item.SeriesName;
  return { id: item.Id, title: episode ? item.SeriesName! : item.Name, poster: posterUrl, ...extra };
}

/** Une carte d'une rangée de la fiche (titres proches, collection, épisode). */
export function titleOfFicheCard(card: LibraryFicheCard, extra: Extra = {}): LibraryTitle {
  return { id: card.id, title: card.name, poster: card.wide ? null : card.imageUrl, ...extra };
}

/** Une recommandation : dans la bibliothèque, ou à demander. `why` : la phrase, que la rangée sait déjà écrire. */
export function titleOfReco(card: DiscoveryRecoCard, extra: Extra = {}): LibraryTitle | AbsentTitle {
  const face = { title: card.title, poster: card.posterUrl, ...extra };
  return card.jellyfinItemId ? { id: card.jellyfinItemId, ...face } : { key: card.key, year: card.year, ...face };
}
