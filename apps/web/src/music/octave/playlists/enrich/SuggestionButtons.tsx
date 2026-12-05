/**
 * Octave (web) — les deux gestes d'une rangée SUGGÉRÉE par « Enrichir » (M-18) : « Ajouter à la playlist »
 * (seulement si le compte peut y ajouter) et « Ne plus proposer ». Toujours visibles (pas seulement au survol) :
 * une suggestion se décide d'un coup d'œil. Un geste ne lit jamais la rangée (le clic ne remonte pas).
 */

import { EyeSlashIcon as EyeSlash } from "@phosphor-icons/react/dist/csr/EyeSlash";
import { PlusCircleIcon as PlusCircle } from "@phosphor-icons/react/dist/csr/PlusCircle";
import { useTranslation } from "react-i18next";

const button =
  "octave-press flex h-8 w-8 shrink-0 cursor-pointer items-center justify-center rounded-full hover:bg-octave-hover focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-line-focus";

export function SuggestionButtons({ title, onAdd, onBlock }: { title: string; onAdd: (() => void) | null; onBlock: () => void }) {
  const { t } = useTranslation("music");
  return (
    <span className="flex items-center" data-suggestion-actions>
      {onAdd && (
        <button type="button" onClick={(e) => { e.stopPropagation(); onAdd(); }} onKeyDown={(e) => e.stopPropagation()} className={`${button} text-octave-accent-text`} aria-label={`${t("suggestions.enrich.add")} — ${title}`} title={t("suggestions.enrich.add")}>
          <PlusCircle className="h-5 w-5" aria-hidden />
        </button>
      )}
      <button type="button" onClick={(e) => { e.stopPropagation(); onBlock(); }} onKeyDown={(e) => e.stopPropagation()} className={`${button} text-content-tertiary hover:text-content-primary`} aria-label={`${t("suggestions.enrich.block")} — ${title}`} title={t("suggestions.enrich.block")}>
        <EyeSlash className="h-4 w-4" aria-hidden />
      </button>
    </span>
  );
}
