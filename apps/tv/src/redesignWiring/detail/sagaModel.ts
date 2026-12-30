import { sagaTitle, type SagaView } from "@tentacle-tv/shared";
import type { TFunction } from "i18next";

/** L'en-tête de la rangée d'une collection : son nom, et « Collection de 8 films, 2 vus ». Pur. */
export function sagaHeadOf(view: SagaView, t: TFunction): { title: string; summary: string } {
  const films = t("media:sagaFilms", { count: view.partCount ?? view.entries.length });
  const watched = view.watched > 0 ? [t("media:sagaWatched", { count: view.watched })] : [];
  return { title: sagaTitle(t, view), summary: [t("tvDetail:collectionOf", { films }), ...watched].join(", ") };
}
