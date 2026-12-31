import { useCallback, useMemo } from "react";
import { Platform } from "react-native";
import { setPlaybackSettings, useOwnPlaybackSettings, useServerCapability, useStillWatchingSettings, useTrendingNowSetting, useUserId } from "@tentacle-tv/api-client";
import { detectPreset, presetSettings, uiLanguage, type PlaybackPreset } from "@tentacle-tv/shared";
import type { FilmMode } from "@tentacle-tv/theme";
import { SCRUB_COUNTDOWN_DELAYS, type CardSize, type ScrubCountdownSettings } from "@tentacle-tv/tv-core";
import type {
  InterfaceLanguage,
  LibraryPrefModel,
  LibrarySettingKey,
  SettingKey,
  SettingsAbout,
  SettingsAccount,
  SettingsPlayback,
  SwitchKey,
} from "../../redesign/screens/settings/settingsTypes";
import { useServerLabel } from "../../core/useServerLabel";
import { useAccountActions } from "../../hooks/useAccountActions";
import { useInterfaceLanguage } from "../../hooks/useInterfaceLanguage";
import { useLibraryTrackPrefs } from "../../hooks/useLibraryTrackPrefs";
import { usePairedAccount } from "../../hooks/usePairedAccount";
import { useVerifiedImage } from "../../hooks/useVerifiedImage";
import { useDevicePhotoAccess } from "../avatars/devicePhotoAccess";
import { useOwnPhotoState } from "../avatars/ownPhoto";
import {
  exoMatchFrameRateStore,
  exoTunnelingStore,
  useExoMatchFrameRate,
  useExoTunneling,
} from "../../lib/exoSettings";
import { bootSoundStore } from "../../lib/bootSoundSetting";
import { cardSizeStore } from "../../lib/cardSize";
import { liquidGlassStore } from "../../lib/liquidGlass";
import { useScrubCountdownSettings } from "../../lib/scrubCountdownSettings";
import { TV_PLATFORM_LABEL } from "../../lib/platformLabel";
import { themeStore } from "../../lib/themeSetting";
import {
  trailerPreviewDelayStore,
  trailerPreviewSoundStore,
  trailerPreviewsStore,
  useTrailerPreviewDelay,
  useTrailerPreviewSound,
  useTrailerPreviewsEnabled,
} from "../../lib/trailerPreviewSettings";

// Source unique des versions : versions.json à la racine du monorepo (champ tv).
const TV_VERSION: string = require("../../../../../versions.json").tv ?? "0.0.0";

/**
 * Ce que la vue des réglages reçoit, résolu — sur les hooks partagés avec les
 * réglages d'Android TV (compte, pistes par bibliothèque, langue, actions) —
 * et ce qu'écrivent ses lignes (`toggle`, `choose`). Le volet ouvert est un état
 * d'écran (`useSettingChoice`).
 */
export function useSettingsModel() {
  const paired = usePairedAccount();
  const portrait = useVerifiedImage(paired.portraitUrl);
  const { logout, changeServer } = useAccountActions();
  const { language, change: changeLanguage } = useInterfaceLanguage();
  const { libraries, choose: chooseTrack, reset } = useLibraryTrackPrefs();
  const preset = detectPreset(useOwnPlaybackSettings());
  const tunneling = useExoTunneling();
  const matchFrameRate = useExoMatchFrameRate();
  const scrub = useScrubCountdownSettings();
  const scrubSettings = scrub.settings;
  const updateScrub = scrub.update;
  const previewCapable = useServerCapability("trailers.preview");
  const previewsEnabled = useTrailerPreviewsEnabled();
  const previewSound = useTrailerPreviewSound();
  const previewDelay = useTrailerPreviewDelay();
  // « Vous regardez encore ? » : réglage du COMPTE, écrit au serveur (copie locale pour le hors ligne).
  const stillWatching = useStillWatchingSettings();
  const stillWatchingSettings = stillWatching.available ? stillWatching.settings : null;
  // « Tendances actuelles » en tête de « Pour vous » : préférence du compte.
  const trendingNow = useTrendingNowSetting();

  // La galerie des avatars : rien face à un serveur qui ne déclare pas `avatars.devicePhoto`,
  // ni pour le compte de démonstration (revue Apple), dont la photo ne change pas.
  const photoCapable = useDevicePhotoAccess() === true;
  const userId = useUserId();
  const ownPhoto = useOwnPhotoState(photoCapable ? userId : null);
  const photo = photoCapable ? (ownPhoto === false ? "choose" : "change") : null;

  const name = paired.name ?? "—";
  const serverUrl = useServerLabel(paired.serverUrl);
  const account = useMemo<SettingsAccount>(
    () => ({ name, avatarUri: portrait, serverUrl, deviceLabel: TV_PLATFORM_LABEL, photo }),
    [name, portrait, serverUrl, photo],
  );

  const libraryModels = useMemo<LibraryPrefModel[]>(
    () => libraries.map((library) => ({
      id: library.id,
      name: library.name,
      customized: library.customized,
      values: Object.fromEntries(library.settings.map((setting) => [setting.key, setting.value])) as Record<LibrarySettingKey, string>,
    })),
    [libraries],
  );

  const interfaceLanguage: InterfaceLanguage = uiLanguage(language);
  const playback = useMemo<SettingsPlayback>(
    () => ({
      preset,
      interfaceLanguage,
      libraries: libraryModels,
      // Réglages d'APPAREIL du décodeur : ExoPlayer n'existe que sur Android TV.
      device: Platform.OS === "android" ? { tunneling, matchFrameRate } : null,
      // L'avance rapide réglable n'existe que sur le lecteur d'Apple TV.
      scrubCountdown: Platform.OS === "ios"
        ? { outcome: scrubSettings.outcome, delaySeconds: scrubSettings.delaySeconds, delays: SCRUB_COUNTDOWN_DELAYS }
        : null,
      // Les aperçus au focus : rien à régler face à un serveur qui n'en sert pas.
      trailerPreviews: previewCapable ? { enabled: previewsEnabled, sound: previewSound, delay: previewDelay } : null,
      // Rien face à un serveur qui ne déclare pas `playback.stillWatching`.
      stillWatching: stillWatchingSettings,
    }),
    [preset, interfaceLanguage, libraryModels, tunneling, matchFrameRate, scrubSettings, previewCapable, previewsEnabled, previewSound, previewDelay, stillWatchingSettings],
  );

  const about = useMemo<SettingsAbout>(
    () => ({ version: TV_VERSION, serverUrl, userName: name, deviceLabel: TV_PLATFORM_LABEL }),
    [serverUrl, name],
  );

  /** Ce qui bascule d'un OK, réglage par réglage ; le bandeau et le code PIN sont à leurs crochets. */
  const changeStillWatching = stillWatching.set;
  const setTrending = trendingNow.setEnabled;
  const toggle = useCallback((setting: SwitchKey, next: boolean) => {
    switch (setting) {
      case "trailerPreviews": return trailerPreviewsStore.set(next);
      case "trailerPreviewSound": return trailerPreviewSoundStore.set(next);
      case "stillWatching": return changeStillWatching({ enabled: next });
      case "tunneling": return exoTunnelingStore.set(next);
      case "matchFrameRate": return exoMatchFrameRateStore.set(next);
      case "liquidGlass": return liquidGlassStore.set(next);
      case "bootSound": return bootSoundStore.set(next);
      case "trendingNow": return setTrending(next);
    }
  }, [changeStillWatching, setTrending]);

  /** Ce qu'écrit un choix du volet. */
  const choose = useCallback((setting: SettingKey, value: string) => {
    switch (setting) {
      case "preset": return setPlaybackSettings(presetSettings(value as Exclude<PlaybackPreset, "custom">));
      case "trailerDelay": return trailerPreviewDelayStore.set(Number(value));
      case "stillWatchingAfter": return changeStillWatching({ afterMs: Number(value) });
      case "stillWatchingCountdown": return changeStillWatching({ countdownMs: Number(value) });
      case "scrubOutcome": return updateScrub({ outcome: value as ScrubCountdownSettings["outcome"] });
      case "scrubDelay": return updateScrub({ delaySeconds: Number(value) as ScrubCountdownSettings["delaySeconds"] });
      case "language": return changeLanguage(value as InterfaceLanguage);
      case "languageReset": return reset(value);
      case "cardSize": return cardSizeStore.set(value as CardSize);
      case "filmMode": return themeStore.setFilmMode(value as FilmMode);
      // Le bandeau, le mode Lite et le code PIN ont leur propre suite (`useSettingChoice`).
      case "hero": case "lite": case "pin": return undefined;
    }
  }, [changeStillWatching, updateScrub, changeLanguage, reset]);

  return { account, playback, about, libraries, chooseTrack, toggle, choose, onChangeServer: changeServer, onLogout: logout };
}

export type SettingsModel = ReturnType<typeof useSettingsModel>;
