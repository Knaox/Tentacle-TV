import { memo } from "react";
import { View } from "react-native";
import { useTranslation } from "react-i18next";
import {
  PRESET_HINT_KEYS, PRESET_LABEL_KEYS, SELECTABLE_PRESETS, type PlaybackPreset, type StillWatchingSettings,
} from "@tentacle-tv/shared";
import { LibraryPrefRows } from "./LibraryPrefRows";
import { ScrubCountdownSection } from "./ScrubCountdownSection";
import { GroupTitle, Hint, PanelTitle, PillChoices } from "./settingsParts";
import { StillWatchingSection } from "./StillWatchingSection";
import { ToggleRow } from "./ToggleRow";
import { TrailerPreviewSection } from "./TrailerPreviewSection";
import type { InterfaceLanguage, LibrarySettingKey, SettingsPlayback, SettingsScrubCountdown } from "./settingsTypes";

/**
 * L'onglet Lecture, de haut en bas :
 * 1. « Ce que fait le lecteur » — UN choix parmi les modes du compte
 *    (`SELECTABLE_PRESETS`) ; « Personnalisé » se LIT (réglé sur ordinateur),
 *    il ne se choisit pas ;
 * 2. Apple TV seulement : l'avance rapide — ce que fait son décompte, et
 *    quand (`ScrubCountdownSection`, réglage du profil) ;
 * 3. les aperçus de bande-annonce au focus des cartes, si le serveur en sert
 *    (`TrailerPreviewSection`, réglages du téléviseur) ;
 * 3 bis. Android TV seulement : le décodeur de CE téléviseur (tunnel, fréquence) ;
 * 4. la langue de l'interface ;
 * 5. les pistes par défaut de chaque bibliothèque.
 * Branchement : `useOwnPlaybackSettings` + `detectPreset` / `setPlaybackSettings`
 * (`presetSettings`), `useExoTunneling` / `useExoMatchFrameRate`,
 * `useSetInterfaceLanguage` (+ `i18n.changeLanguage`, `tentacle_language`),
 * `useScrubCountdownSettings`, `useStillWatchingSettings`.
 */

export interface PlaybackPanelProps {
  playback: SettingsPlayback;
  onSelectPreset?: (preset: Exclude<PlaybackPreset, "custom">) => void;
  onSelectLanguage?: (language: InterfaceLanguage) => void;
  onOpenLibrarySetting?: (libraryId: string, key: LibrarySettingKey) => void;
  onResetLibrary?: (libraryId: string) => void;
  onToggleTunneling?: (next: boolean) => void;
  onToggleMatchFrameRate?: (next: boolean) => void;
  onSelectScrubOutcome?: (outcome: SettingsScrubCountdown["outcome"]) => void;
  onSelectScrubDelay?: (seconds: number) => void;
  onChangeStillWatching?: (patch: Partial<StillWatchingSettings>) => void;
  onToggleTrailerPreviews?: (next: boolean) => void;
  onToggleTrailerPreviewSound?: (next: boolean) => void;
  onSelectTrailerPreviewDelay?: (delay: number) => void;
}

const LANGUAGES: Array<{ code: InterfaceLanguage; label: string }> = [
  { code: "fr", label: "Français" },
  { code: "en", label: "English" },
];

export const PlaybackPanel = memo(function PlaybackPanel({
  playback,
  onSelectPreset,
  onSelectLanguage,
  onOpenLibrarySetting,
  onResetLibrary,
  onToggleTunneling,
  onToggleMatchFrameRate,
  onSelectScrubOutcome,
  onSelectScrubDelay,
  onChangeStillWatching,
  onToggleTrailerPreviews,
  onToggleTrailerPreviewSound,
  onSelectTrailerPreviewDelay,
}: PlaybackPanelProps) {
  const { t } = useTranslation("preferences");
  const { preset, device } = playback;
  return (
    <View>
      <PanelTitle title={t("sectionPlayback")} />
      <PillChoices
        label={t("playbackModeLabel")}
        choices={[...SELECTABLE_PRESETS, ...(preset === "custom" ? (["custom"] as const) : [])].map((value) => ({
          key: value,
          label: t(PRESET_LABEL_KEYS[value]),
          selected: preset === value,
          focusKey: `settings:preset:${value}`,
          // « Personnalisé » se lit (réglé sur ordinateur), il ne se choisit pas.
          onPress: onSelectPreset && value !== "custom" ? () => onSelectPreset(value) : undefined,
        }))}
      />
      <Hint>{t(PRESET_HINT_KEYS[preset])}</Hint>
      <Hint>{t("playbackAdvancedOnDesktop")}</Hint>

      {playback.scrubCountdown ? (
        <ScrubCountdownSection model={playback.scrubCountdown} onSelectOutcome={onSelectScrubOutcome} onSelectDelay={onSelectScrubDelay} />
      ) : null}

      {playback.stillWatching ? <StillWatchingSection model={playback.stillWatching} onChange={onChangeStillWatching} /> : null}

      {playback.trailerPreviews ? (
        <TrailerPreviewSection
          model={playback.trailerPreviews}
          onToggleEnabled={onToggleTrailerPreviews}
          onToggleSound={onToggleTrailerPreviewSound}
          onSelectDelay={onSelectTrailerPreviewDelay}
        />
      ) : null}

      {device ? (
        <>
          <GroupTitle title={t("videoEngineTitle")} note={t("videoEngineDevice")} />
          <ToggleRow
            title={t("exoTunnelingLabel")}
            description={t("exoTunnelingHint")}
            value={device.tunneling}
            onLabel={t("reglageActive")}
            offLabel={t("reglageDesactive")}
            focusKey="settings:tunneling"
            onToggle={onToggleTunneling}
          />
          <ToggleRow
            title={t("exoMatchFrameRateLabel")}
            description={t("exoMatchFrameRateHint")}
            value={device.matchFrameRate}
            onLabel={t("reglageActive")}
            offLabel={t("reglageDesactive")}
            focusKey="settings:matchFrameRate"
            onToggle={onToggleMatchFrameRate}
          />
        </>
      ) : null}

      <GroupTitle title={t("interfaceLanguage")} />
      <PillChoices
        choices={LANGUAGES.map(({ code, label }) => ({
          key: code,
          label,
          selected: playback.interfaceLanguage === code,
          focusKey: `settings:lang:${code}`,
          onPress: onSelectLanguage ? () => onSelectLanguage(code) : undefined,
        }))}
      />

      {playback.libraries.length ? (
        <>
          <GroupTitle title={t("title")} note={t("subtitle")} />
          {playback.libraries.map((library, index) => (
            <LibraryPrefRows
              key={library.id}
              library={library}
              focusPrefix={`settings:lib:${index}`}
              onOpen={onOpenLibrarySetting ? (key) => onOpenLibrarySetting(library.id, key) : undefined}
              onReset={onResetLibrary ? () => onResetLibrary(library.id) : undefined}
            />
          ))}
        </>
      ) : null}
    </View>
  );
});
