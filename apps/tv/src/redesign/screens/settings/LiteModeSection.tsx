import { memo } from "react";
import { useTranslation } from "react-i18next";
import { GroupTitle, Hint, PillChoices } from "./settingsParts";
import type { SettingsRenderTier } from "./settingsTypes";

/**
 * La section « Mode Lite » de l'onglet Apparence (Android TV seulement) :
 * Automatique · Activé · Désactivé, en pastilles comme les autres choix
 * uniques ; dessous, ce qu'a détecté l'appareil (la raison de
 * l'automatique), puis ce que fait un changement — l'interface se relance,
 * la session reste. Le réglage vit dans le natif (lu avant la première
 * image) : `onSelectMode` l'écrit et recharge.
 */

const MODES = [
  // Automatique : l'appareil décide ; Activé : le rendu allégé ; Désactivé : tous les effets.
  { value: "auto", labelKey: "liteModeAuto" },
  { value: "on", labelKey: "reglageActive" },
  { value: "off", labelKey: "reglageDesactive" },
] as const;

/** La raison détectée → sa phrase (`preferences:liteReason*`). */
const REASON_KEYS: Readonly<Record<string, string>> = {
  lowRamDevice: "liteReasonLowRamDevice",
  lowRam: "liteReasonLowRam",
  weakCores: "liteReasonWeakCores",
  slowBench: "liteReasonSlowBench",
  capable: "liteReasonCapable",
  unknown: "liteReasonUnknown",
};

export const LiteModeSection = memo(function LiteModeSection({ model, onSelectMode }: {
  model: SettingsRenderTier;
  onSelectMode?: (mode: SettingsRenderTier["mode"]) => void;
}) {
  const { t } = useTranslation("preferences");
  const reasonKey = REASON_KEYS[model.detected.reason] ?? "liteReasonUnknown";
  return (
    <>
      <GroupTitle title={t("liteModeTitle")} note={t("liteModeCaption")} />
      <PillChoices
        choices={MODES.map((choice) => ({
          key: choice.value,
          label: t(choice.labelKey),
          selected: model.mode === choice.value,
          focusKey: `settings:lite:${choice.value}`,
          onPress: onSelectMode && model.mode !== choice.value ? () => onSelectMode(choice.value) : undefined,
        }))}
      />
      <Hint>{t("liteModeDetected", { reason: t(reasonKey, { detail: model.detected.detail ?? "" }) })}</Hint>
      {model.forced ? <Hint strong>{t("liteModeForced")}</Hint> : null}
      <Hint>{t("liteModeReloadHint")}</Hint>
    </>
  );
});
