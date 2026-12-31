/** Octave mobile — une ambiance que la recherche nomme : sa carte, avant les résultats. */
import { memo } from "react";
import { useTranslation } from "react-i18next";
import type { ExternalMusicMood } from "@tentacle-tv/shared/music";
import { MOOD_WIDTH, MoodCard } from "../home/MoodCard";
import { Shelf } from "../ui/Shelf";

export const MoodResults = memo(function MoodResults({ moods }: { moods: readonly ExternalMusicMood[] }) {
  const { t } = useTranslation("music");
  return <Shelf title={t("moods.resultKicker")} items={moods} keyOf={(mood) => mood.id} render={(mood) => <MoodCard mood={mood} width={MOOD_WIDTH} />} width={MOOD_WIDTH} dark />;
});
