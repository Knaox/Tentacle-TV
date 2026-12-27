/** Octave mobile — une ambiance que la recherche nomme : sa carte, avant les résultats. */
import { memo, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useMusicMoods } from "@tentacle-tv/api-client";
import { moodsNamedBy } from "@tentacle-tv/shared/octave";
import { useOctavePagesProvider } from "../env/pagesEnv";
import { MOOD_WIDTH, MoodCard } from "../home/MoodCard";
import { Shelf } from "../ui/Shelf";

export const MoodResults = memo(function MoodResults({ query }: { query: string }) {
  const { t, i18n } = useTranslation("music");
  const { moods } = useMusicMoods(useOctavePagesProvider(), i18n.language);
  const named = useMemo(() => moodsNamedBy(query, moods), [query, moods]);
  return <Shelf title={t("moods.resultKicker")} items={named} keyOf={(mood) => mood.id} render={(mood) => <MoodCard mood={mood} width={MOOD_WIDTH} />} width={MOOD_WIDTH} />;
});
