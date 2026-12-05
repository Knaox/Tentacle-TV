/**
 * Octave (web) — le bandeau d'une playlist ENRICHIE (M-18) : ce qui se passe (tirage en cours, rien à proposer,
 * panne), la règle hors ligne (« Gardé sur cet appareil après N écoutes complètes ») et « Autres suggestions » (un
 * nouveau tirage, à la demande seulement — jamais à l'affichage).
 */

import { ArrowsClockwiseIcon as Refresh } from "@phosphor-icons/react/dist/csr/ArrowsClockwise";
import { SparkleIcon as Sparkle } from "@phosphor-icons/react/dist/csr/Sparkle";
import { useTranslation } from "react-i18next";
import type { MusicEnrich } from "@tentacle-tv/api-client";

export function EnrichBar({ enrich }: { enrich: MusicEnrich }) {
  const { t } = useTranslation("music");
  if (!enrich.enabled) return null;
  const keepAfter = enrich.state?.keepAfterPlays ?? null;
  const status = enrich.preparing
    ? t("suggestions.enrich.preparing")
    : enrich.failed
      ? t("suggestions.enrich.failed")
      : enrich.suggestions.length === 0
        ? t("suggestions.enrich.empty")
        : keepAfter !== null
          ? t("suggestions.enrich.keptAfter", { count: keepAfter })
          : t("suggestions.enrich.hint");
  const waiting = enrich.busy || enrich.preparing;
  return (
    <div className="mb-3 flex min-h-11 items-center gap-2 rounded-panel border border-line-subtle bg-octave-hover pl-3" data-enrich-bar>
      <Sparkle className="h-4 w-4 shrink-0 text-octave-accent-text" weight="fill" aria-hidden />
      <p className="min-w-0 flex-1 text-sm text-content-secondary" aria-live="polite">{status}</p>
      <button
        type="button"
        onClick={() => void enrich.refresh()}
        disabled={waiting}
        className="flex min-h-11 shrink-0 cursor-pointer items-center gap-1.5 rounded-full px-3 text-sm font-semibold text-octave-accent-text hover:bg-fill-subtle focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-line-focus disabled:cursor-default disabled:opacity-40"
      >
        <Refresh className={`h-4 w-4${waiting ? " motion-safe:animate-spin" : ""}`} aria-hidden />
        {t("suggestions.enrich.refresh")}
      </button>
    </div>
  );
}
