/**
 * Octave — la marque d'un titre SUGGÉRÉ (vague 4M) : lecture continue dans la file (M-17), titres intercalés par
 * « Enrichir » dans une playlist (M-18). L'icône ET le mot (jamais la couleur seule), au ton de l'accent.
 */

import { memo } from "react";
import { SparkleIcon as Sparkle } from "@phosphor-icons/react/dist/csr/Sparkle";
import { useTranslation } from "react-i18next";

export const SuggestedMark = memo(function SuggestedMark() {
  const { t } = useTranslation("music");
  return (
    <span className="inline-flex shrink-0 items-center gap-1 text-octave-accent-text" data-suggested>
      <Sparkle className="h-3.5 w-3.5" weight="fill" aria-hidden />
      <span>{t("suggestions.badge")}</span>
    </span>
  );
});
