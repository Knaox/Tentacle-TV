import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { useWords } from "@/components/collection/useWords";
import { titleSheetIntent } from "@/title/useTitleGestures";
import { putOn } from "../session/roomGate";
import { useRoomSession } from "../session/roomStore";

export interface HallProgram {
  id: string;
  title: string;
  /** L'épisode, ou l'année et la durée. */
  line: string | null;
  backdrop: string | null;
  poster: string | null;
}

/** Le titre que montre la salle ; `null` : rien au programme ; `undefined` : on ne le connaît pas encore. */
export function useHallProgram(): HallProgram | null | undefined {
  const { t } = useTranslation("titleMobile");
  const words = useWords();
  const session = useRoomSession();
  const itemId = session?.isInGroup ? session.shownItemId : null;
  const { data: view, status } = useCoreQuery(itemId ? titleSheetIntent(itemId) : null);
  // Une série choisie sans son épisode : la salle montre celui qui se lira, l'entamé ou le premier pas vu.
  const episode = view?.kind === "Series" && view.id === session?.waitingItemId ? view.play?.itemId : undefined;
  useEffect(() => { if (episode) putOn({ itemId: episode }); }, [episode]);
  if (!itemId) return null;
  if (!view || view.id !== itemId) return status === "refused" ? null : undefined;
  const { seasonNumber: season, episodeNumber } = view;
  const line = view.kind === "Episode" && episodeNumber !== null
    ? [season ? t("player:chrome.episodeLine", { season, episode: episodeNumber }) : t("player:episodeNumber", { number: episodeNumber }), view.name].join(", ")
    : view.note.map(words).join(", ");
  return { id: view.id, title: view.seriesName ?? view.name, line: line || null, backdrop: view.backdropUrl, poster: view.posterUrl };
}
