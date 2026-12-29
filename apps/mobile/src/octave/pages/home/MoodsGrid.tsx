/** Octave mobile — les AMBIANCES de l'extension de musique, en cases, dans son ordre. Sans extension qui en sert : rien. */
import { memo } from "react";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { ExternalMusicMood } from "@tentacle-tv/shared/music";
import { DarkSkin, Grid, Section } from "@/kit";
import { rowsOf } from "../ui/rowArt";
import { MoodCard } from "./MoodCard";

export const MoodsGrid = memo(function MoodsGrid({ title }: { title: string }) {
  const { i18n } = useTranslation("music");
  const told = useCoreQuery({ domain: "octave", type: "extensionRows", call: "moods", lang: i18n.language }).data as readonly unknown[] | null | undefined;
  const moods = rowsOf<ExternalMusicMood>(told ?? []);
  if (moods.length === 0) return null;
  return (
    <Section title={title}>
      {/* Un nom posé sur une couleur sombre se lit en blanc, en thème clair aussi. */}
      <DarkSkin><Grid items={moods} keyOf={(mood) => mood.id} render={(mood, cell) => <MoodCard mood={mood} width={cell} />} columns={2} min={180} gap={12} /></DarkSkin>
    </Section>
  );
});
