/**
 * Octave (web) — « Lecture continue » (M-17) dans les Réglages d'Octave, sous la transition douce (même section
 * « Lecture ») : seulement si le serveur sait suggérer (capacité `music.suggestions`) ; allumée par défaut.
 */

import { useTranslation } from "react-i18next";
import { useServerCapability } from "@tentacle-tv/api-client";
import { ToggleSwitch } from "../../../components/settings/ToggleSwitch";
import { setContinuousPlay, useContinuousPlay } from "./continuousPlayStore";

export function ContinuousPlaySetting() {
  const { t } = useTranslation("music");
  const capable = useServerCapability("music.suggestions");
  const on = useContinuousPlay();
  if (!capable) return null;
  return (
    <div className="flex items-start justify-between gap-4 border-t border-line-subtle p-5" data-continuous-play>
      <div className="min-w-0">
        <p className="text-sm font-medium text-content-primary">{t("suggestions.continuous.label")}</p>
        <p className="mt-1 text-xs leading-relaxed text-content-tertiary">{t("suggestions.continuous.hint")}</p>
      </div>
      <ToggleSwitch checked={on} onChange={setContinuousPlay} label={t("suggestions.continuous.label")} />
    </div>
  );
}
