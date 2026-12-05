/**
 * Octave (web) — « Enrichir » (M-18) : le rond de la tête d'une playlist, à côté de « garder ». Allumé : l'étincelle
 * pleine sur l'accent ; pendant un tirage, elle pulse. Posé seulement si le serveur l'offre (`useMusicEnrich().offered`).
 */

import { SparkleIcon as Sparkle } from "@phosphor-icons/react/dist/csr/Sparkle";
import { useTranslation } from "react-i18next";
import type { MusicEnrich } from "@tentacle-tv/api-client";

export function EnrichButton({ enrich, className = "" }: { enrich: MusicEnrich; className?: string }) {
  const { t } = useTranslation("music");
  const on = enrich.enabled;
  const waiting = enrich.busy || enrich.preparing;
  const label = t(on ? "suggestions.enrich.turnOff" : "suggestions.enrich.turnOn");
  return (
    <button
      type="button"
      role="switch"
      aria-checked={on}
      aria-busy={waiting}
      aria-label={label}
      title={`${t("suggestions.enrich.label")} — ${t("suggestions.enrich.hint")}`}
      disabled={enrich.busy}
      onClick={() => void enrich.setEnabled(!on)}
      data-enrich-toggle={on ? "on" : "off"}
      className={`flex shrink-0 cursor-pointer items-center justify-center rounded-full transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-line-focus disabled:cursor-wait ${
        on ? "bg-octave-accent text-white hover:brightness-110" : "text-content-secondary hover:bg-fill-subtle hover:text-content-primary"
      } ${className}`}
    >
      <Sparkle className={`h-5 w-5${waiting ? " motion-safe:animate-pulse" : ""}`} weight={on ? "fill" : "regular"} aria-hidden />
    </button>
  );
}
