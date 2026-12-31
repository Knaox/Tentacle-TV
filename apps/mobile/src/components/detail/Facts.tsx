import { memo, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useWhenTexts } from "@tentacle-tv/api-client";
import type { LibraryFicheView } from "@tentacle-tv/core/generated/LibraryFicheView";
import { Panel, Row, Section } from "@/kit";
import { useWords } from "@/components/collection/useWords";

/** INFORMATIONS : ce qu'on sait du titre et de son fichier, une ligne par fait connu ; aucune : pas de section. */
export const Facts = memo(function Facts({ view }: { view: LibraryFicheView }) {
  const { t } = useTranslation("titleMobile");
  const words = useWords();
  const lines = view.factLines;
  // L'heure de fin se compte de l'ouverture de la fiche, et de ce qu'il reste à voir.
  const left = lines.find(({ key }) => key === "runtime")?.left ?? null;
  const ends = useMemo(() => (left ? [{ atMs: Date.now() + left * 60_000, style: "clock" as const }] : []), [left]);
  const [end] = useWhenTexts(ends);
  if (lines.length === 0) return null;
  return (
    <Section title={t("facts")}>
      <Panel>
        {lines.map(({ key, value, note }) => (
          <Row key={key} title={t(key)} value={key === "runtime" && end ? t("runtimeUntil", { length: words(value), time: end }) : words(value)} note={note ?? undefined} />
        ))}
      </Panel>
    </Section>
  );
});
