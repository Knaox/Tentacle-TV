/** Octave mobile — d'où vient la musique à importer : un lien, un album de la bibliothèque, des fichiers. Un seul : rien. */
import { memo } from "react";
import { useTranslation } from "react-i18next";
import { Segmented } from "@/kit";

export type ImportMode = "link" | "album" | "files";

export const ModeSwitch = memo(function ModeSwitch({ modes, value, onChange }: { modes: readonly ImportMode[]; value: ImportMode; onChange: (mode: ImportMode) => void }) {
  const { t } = useTranslation("musicImport");
  if (modes.length < 2) return null;
  return <Segmented options={modes.map((key) => ({ key, label: t(`mode.${key}`) }))} value={value} onChange={onChange} label={t("mode.label")} />;
});
