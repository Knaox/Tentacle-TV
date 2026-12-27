/** Octave mobile — les AMBIANCES de l'extension de musique, en cases, dans son ordre. Sans extension qui en sert : rien. */
import { memo } from "react";
import { useTranslation } from "react-i18next";
import { useMusicMoods } from "@tentacle-tv/api-client";
import { DarkSkin, Grid, Section } from "@/kit";
import { useOctavePagesProvider } from "../env/pagesEnv";
import { MoodCard } from "./MoodCard";

export const MoodsGrid = memo(function MoodsGrid({ title }: { title: string }) {
  const { i18n } = useTranslation("music");
  const { moods } = useMusicMoods(useOctavePagesProvider(), i18n.language);
  if (moods.length === 0) return null;
  return (
    <Section title={title}>
      {/* Un nom posé sur une couleur sombre se lit en blanc, en thème clair aussi. */}
      <DarkSkin><Grid items={moods} keyOf={(mood) => mood.id} render={(mood, cell) => <MoodCard mood={mood} width={cell} />} columns={2} min={180} gap={12} /></DarkSkin>
    </Section>
  );
});
