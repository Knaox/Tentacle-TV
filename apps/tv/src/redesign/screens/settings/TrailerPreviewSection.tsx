import { memo } from "react";
import { useTranslation } from "react-i18next";
import type { TrailerPreviewDelay } from "@tentacle-tv/shared";
import { TV_TRAILER_PREVIEW_DELAYS } from "@tentacle-tv/tv-core";
import { GroupTitle, Hint, PillChoices } from "./settingsParts";
import { ToggleRow } from "./ToggleRow";
import type { SettingsTrailerPreviews } from "./settingsTypes";

/**
 * Les aperçus de bande-annonce au focus des cartes (Réglages › Lecture) : les
 * allumer, leur son, et le DÉLAI avant la première image — réglages de CE
 * téléviseur. Le son et le délai ne paraissent que les aperçus allumés (régler
 * une fonction éteinte n'a pas de sens). Absente quand le serveur ne sait pas
 * servir d'aperçu (capacité `trailers.preview`).
 */
export const TrailerPreviewSection = memo(function TrailerPreviewSection({
  model,
  onToggleEnabled,
  onToggleSound,
  onSelectDelay,
}: {
  model: SettingsTrailerPreviews;
  onToggleEnabled?: (next: boolean) => void;
  onToggleSound?: (next: boolean) => void;
  onSelectDelay?: (delay: TrailerPreviewDelay) => void;
}) {
  const { t } = useTranslation(["trailerPreview", "preferences"]);
  return (
    <>
      <GroupTitle title={t("trailerPreview:settingSection")} />
      <ToggleRow
        title={t("trailerPreview:tvSettingTitle")}
        description={t("trailerPreview:tvSettingDescription")}
        value={model.enabled}
        onLabel={t("preferences:reglageActive")}
        offLabel={t("preferences:reglageDesactive")}
        focusKey="settings:trailerPreviews"
        onToggle={onToggleEnabled}
      />
      {model.enabled ? (
        <>
          <ToggleRow
            title={t("trailerPreview:tvSoundTitle")}
            description={t("trailerPreview:tvSoundDescription")}
            value={model.sound}
            onLabel={t("preferences:reglageActive")}
            offLabel={t("preferences:reglageDesactive")}
            focusKey="settings:trailerPreviewSound"
            onToggle={onToggleSound}
          />
          <PillChoices
            label={t("trailerPreview:delayTitle")}
            choices={TV_TRAILER_PREVIEW_DELAYS.map((delay) => ({
              key: String(delay),
              label: t(`trailerPreview:delay_${delay}`),
              selected: model.delay === delay,
              focusKey: `settings:trailerPreviewDelay:${delay}`,
              onPress: onSelectDelay ? () => onSelectDelay(delay) : undefined,
            }))}
          />
          <Hint>{t("trailerPreview:tvDelayDescription")}</Hint>
        </>
      ) : null}
    </>
  );
});
