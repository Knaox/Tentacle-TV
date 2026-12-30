import { memo } from "react";
import { useTranslation } from "react-i18next";
import { settingChoices, type ChoiceSource } from "./settingsChoices";
import { GroupTitle, PanelBody, PanelTitle, ValueRow } from "./settingsParts";
import { ToggleRow } from "./ToggleRow";
import type { SettingKey, SwitchKey } from "./settingsTypes";

/**
 * Lecture : les sauts et l'enchaînement (le mode du compte), les
 * bandes-annonces au focus (réglages du téléviseur), « Vous regardez encore ? »
 * (réglage du compte), puis ce qui ne vaut que pour l'appareil — l'avance
 * rapide sur Apple TV, le décodeur sur Android TV. Un groupe que le serveur ou
 * la plateforme n'offre pas arrive absent du modèle : il ne paraît pas ; le
 * détail d'une fonction coupée non plus.
 */
export const PlaybackPanel = memo(function PlaybackPanel({ source, onOpen, onToggle }: {
  source: ChoiceSource;
  onOpen?: (setting: SettingKey) => void;
  onToggle?: (setting: SwitchKey, next: boolean) => void;
}) {
  const { t } = useTranslation(["settingsTv", "preferences", "trailerPreview"]);
  const { trailerPreviews, stillWatching, scrubCountdown, device } = source.playback;
  const row = (setting: SettingKey, title: string, note?: string) => (
    <ValueRow setting={setting} title={title} note={note} list={settingChoices(setting, source, t)} onOpen={onOpen} />
  );
  return (
    <PanelBody>
      <PanelTitle title={t("tabs.playback")} />
      {row("preset", t("playback.mode"), t("playback.modeNote"))}
      {trailerPreviews ? (
        <>
          <GroupTitle title={t("playback.previews")} />
          <ToggleRow setting="trailerPreviews" title={t("playback.previewsOn")} note={t("playback.previewsNote")} value={trailerPreviews.enabled} onToggle={onToggle} />
          {trailerPreviews.enabled ? (
            <>
              <ToggleRow setting="trailerPreviewSound" title={t("playback.previewsSound")} value={trailerPreviews.sound} onToggle={onToggle} />
              {row("trailerDelay", t("playback.previewsDelay"))}
            </>
          ) : null}
        </>
      ) : null}
      {stillWatching ? (
        <>
          <GroupTitle title={t("playback.still")} />
          <ToggleRow setting="stillWatching" title={t("playback.stillOn")} value={stillWatching.enabled} onToggle={onToggle} />
          {stillWatching.enabled ? (
            <>
              {row("stillWatchingAfter", t("playback.stillAfter"))}
              {row("stillWatchingCountdown", t("playback.stillCountdown"))}
            </>
          ) : null}
        </>
      ) : null}
      {scrubCountdown ? (
        <>
          <GroupTitle title={t("playback.scrub")} />
          {row("scrubOutcome", t("playback.scrubEnd"))}
          {row("scrubDelay", t("playback.scrubDelay"))}
        </>
      ) : null}
      {device ? (
        <>
          <GroupTitle title={t("playback.device")} />
          <ToggleRow setting="tunneling" title={t("playback.tunneling")} note={t("playback.tunnelingNote")} value={device.tunneling} onToggle={onToggle} />
          <ToggleRow setting="matchFrameRate" title={t("playback.frameRate")} note={t("playback.frameRateNote")} value={device.matchFrameRate} onToggle={onToggle} />
        </>
      ) : null}
    </PanelBody>
  );
});
