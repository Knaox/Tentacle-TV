import { memo, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useWhenTexts } from "@tentacle-tv/api-client";
import type { LibraryFicheView } from "@tentacle-tv/core/generated/LibraryFicheView";
import { Panel, Row, Section } from "@/kit";
import { lengthText } from "@/title/titleWords";

/** L'image du fichier : « H264 1920×1080, HDR10 », sinon ce que la scène en dit. */
function pictureOf({ facts: { tech }, meta }: LibraryFicheView): string {
  const parts = tech?.video ? [tech.video, tech.range] : meta.chips.map((chip) => chip.text);
  return parts.filter(Boolean).join(", ");
}

/** Le détail des pistes, sous leurs langues : « English, Dolby Digital Plus, 5.1 ». */
const tracksOf = ({ facts: { tech } }: LibraryFicheView): string => [...new Set((tech?.audio ?? []).map((track) => track.label))].slice(0, 6).join(" · ");

/** INFORMATIONS : ce qu'on sait du titre et de son fichier. Une ligne sans valeur ne se dessine pas ; aucune : pas de section. */
export const Facts = memo(function Facts({ view }: { view: LibraryFicheView }) {
  const { t } = useTranslation("titleMobile");
  const minutes = view.kind === "Series" || view.kind === "BoxSet" ? null : view.runtimeMinutes;
  // L'heure de fin se compte de l'ouverture de la fiche, et de ce qu'il reste à voir.
  const ends = useMemo(() => (minutes ? [{ atMs: Date.now() + (view.resume?.remainingMinutes ?? minutes) * 60_000, style: "clock" as const }] : []), [minutes, view.resume?.remainingMinutes]);
  const [end] = useWhenTexts(ends);
  const length = minutes ? lengthText(minutes, t) : null;
  const rows = [
    ["originalTitle", view.kind === "Episode" ? null : view.originalTitle],
    ["released", view.facts.released],
    ["runtime", length && end ? t("runtimeUntil", { length, time: end }) : length],
    ["certificate", view.officialRating],
    ["critics", view.criticRating ? t("criticsValue", { score: Math.round(view.criticRating) }) : null],
    ["studios", view.studios.slice(0, 4).join(", ")],
    ["picture", pictureOf(view)],
    ["audio", view.facts.audio.join(", ") || tracksOf(view)],
    ["subtitles", view.facts.subtitles.join(", ")],
  ] as const;
  const shown = rows.filter(([, value]) => !!value);
  if (shown.length === 0) return null;
  return (
    <Section title={t("facts")}>
      <Panel>{shown.map(([key, value]) => <Row key={key} title={t(key)} value={value ?? ""} note={key === "audio" && view.facts.audio.length > 0 ? tracksOf(view) || undefined : undefined} />)}</Panel>
    </Section>
  );
});
