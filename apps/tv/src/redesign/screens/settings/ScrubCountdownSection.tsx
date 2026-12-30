import { memo } from "react";
import { useTranslation } from "react-i18next";
import { GroupTitle, Hint, PillChoices } from "./settingsParts";
import type { SettingsScrubCountdown } from "./settingsTypes";

/**
 * La section « Avance rapide » de l'onglet Lecture (Apple TV) : ce que fait
 * le décompte lancé quand on lâche la télécommande pendant une avance
 * rapide — revenir où l'on était (le défaut) ou reprendre à la nouvelle
 * position —, et son délai. Deux choix uniques en pastilles, comme le mode du
 * lecteur au-dessus ; la phrase du dessous dit, en clair, ce que fera le
 * choix posé. Réglage du profil, rangé sur le téléviseur
 * (`lib/scrubCountdownSettings.ts`).
 */

const OUTCOMES = [
  { value: "return", labelKey: "scrubCountdownReturn" },
  { value: "resume", labelKey: "scrubCountdownResume" },
] as const;

export const ScrubCountdownSection = memo(function ScrubCountdownSection({
  model,
  onSelectOutcome,
  onSelectDelay,
}: {
  model: SettingsScrubCountdown;
  onSelectOutcome?: (outcome: SettingsScrubCountdown["outcome"]) => void;
  onSelectDelay?: (seconds: number) => void;
}) {
  const { t } = useTranslation("preferences");
  const { outcome, delaySeconds } = model;
  return (
    <>
      <GroupTitle title={t("scrubCountdownTitle")} note={t("scrubCountdownCaption")} />
      <PillChoices
        label={t("scrubCountdownEndLabel")}
        choices={OUTCOMES.map((choice) => ({
          key: choice.value,
          label: t(choice.labelKey),
          selected: outcome === choice.value,
          focusKey: `settings:scrubOutcome:${choice.value}`,
          onPress: onSelectOutcome ? () => onSelectOutcome(choice.value) : undefined,
        }))}
      />
      <PillChoices
        label={t("scrubCountdownDelayLabel")}
        choices={model.delays.map((seconds) => ({
          key: String(seconds),
          label: t("scrubCountdownDelay", { seconds }),
          selected: delaySeconds === seconds,
          focusKey: `settings:scrubDelay:${seconds}`,
          onPress: onSelectDelay ? () => onSelectDelay(seconds) : undefined,
        }))}
      />
      <Hint>{t(outcome === "return" ? "scrubCountdownReturnHint" : "scrubCountdownResumeHint", { seconds: delaySeconds })}</Hint>
    </>
  );
});
