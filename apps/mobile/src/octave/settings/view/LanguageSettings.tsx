/** Octave (mobile) — la langue de l'interface : celle du COMPTE, changée ici comme dans Tentacle, avec le même geste. */
import { memo } from "react";
import { useTranslation } from "react-i18next";
import { Caption, Panel } from "@/kit";
import { usePlaybackPrefs } from "@/me/settings/AccountPlayback";
import { LanguageRow } from "@/me/settings/LanguageRow";

export const LanguageSettings = memo(function LanguageSettings() {
  const { t } = useTranslation("octaveShell");
  const { set } = usePlaybackPrefs();
  return (
    <>
      <Caption>{t("settings.language")}</Caption>
      <Panel><LanguageRow onChoose={(value) => void set({ setting: "language", value })} /></Panel>
    </>
  );
});
