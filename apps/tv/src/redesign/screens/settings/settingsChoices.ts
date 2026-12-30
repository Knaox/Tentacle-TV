import {
  PRESET_LABEL_KEYS,
  SELECTABLE_PRESETS,
  STILL_WATCHING_AFTER_CHOICES,
  STILL_WATCHING_COUNTDOWN_CHOICES,
  stillWatchingAfterLabel,
  stillWatchingCountdownLabel,
  type HeroMode,
  type StillWatchingChoice,
  type StillWatchingChoiceLabel,
} from "@tentacle-tv/shared";
import { FILM_MODES, type FilmMode } from "@tentacle-tv/theme";
import { CARD_SIZES, TV_TRAILER_PREVIEW_DELAYS, type CardSize } from "@tentacle-tv/tv-core";
import type { ChoiceListModel, SettingKey, SettingsHome, SettingsPlayback, SettingsProfile, SettingsRenderTier } from "./settingsTypes";

/**
 * Un réglage à choix : UNE liste, lue deux fois — par sa ligne (la valeur
 * retenue, à droite) et par le volet qu'OK ouvre (tous les choix, une coche).
 * Aucune des deux ne peut donc dire autre chose que l'autre. Les pistes des
 * bibliothèques viennent, elles, de l'intégration (`useLibraryTrackPrefs`).
 */

/** Ce que les listes lisent : les modèles de la vue, et les deux réglages que donnent les fournisseurs. */
export interface ChoiceSource {
  playback: SettingsPlayback;
  home?: SettingsHome | null;
  renderTier?: SettingsRenderTier | null;
  pin?: SettingsProfile["pin"] | null;
  cardSize: CardSize;
  filmMode: FilmMode;
}

export type Translate = (key: string, options?: Record<string, unknown>) => string;

const HERO_KEYS: Readonly<Record<HeroMode, string>> = {
  resume: "heroResume", random: "heroRandom", reco: "heroReco", recoMovies: "heroRecoMovies", recoSeries: "heroRecoSeries", fixed: "heroFixed",
};
const CARD_SIZE_KEYS: Readonly<Record<CardSize, string>> = { small: "cardSizeSmall", normal: "cardSizeNormal", large: "cardSizeLarge" };
const LITE_KEYS = { auto: "settingsTv:appearance.liteAuto", on: "settingsTv:on", off: "settingsTv:off" } as const;
const PIN_KEYS = { create: "settingsTv:account.pin", change: "settingsTv:account.pinChange", remove: "settingsTv:account.pinRemove" } as const;
/** La raison détectée → sa phrase (`preferences:liteReason*`). */
const REASON_KEYS: Readonly<Record<string, string>> = {
  lowRamDevice: "liteReasonLowRamDevice", lowRam: "liteReasonLowRam", weakCores: "liteReasonWeakCores",
  slowBench: "liteReasonSlowBench", capable: "liteReasonCapable", unknown: "liteReasonUnknown",
};

const LANGUAGES = [{ value: "fr", label: "Français" }, { value: "en", label: "English" }];

function durations(title: string, choices: readonly StillWatchingChoice[], ms: number, say: (label: StillWatchingChoiceLabel) => string, own: StillWatchingChoiceLabel): ChoiceListModel {
  return { title, options: choices.map((choice) => ({ value: String(choice.ms), label: say(choice.label) })), selected: String(ms), shown: say(own) };
}

export function settingChoices(key: SettingKey, source: ChoiceSource, t: Translate): ChoiceListModel | null {
  const { playback, home, renderTier, pin } = source;
  const { trailerPreviews, stillWatching, scrubCountdown, preset } = playback;
  const say = (label: StillWatchingChoiceLabel) => (label.count === undefined ? t(label.key) : t(label.key, { count: label.count }));
  switch (key) {
    case "preset":
      return {
        title: t("settingsTv:playback.modeTitle"),
        note: preset === "custom" ? t("settingsTv:playback.modeCustom") : undefined,
        options: SELECTABLE_PRESETS.map((value) => ({ value, label: t(`preferences:${PRESET_LABEL_KEYS[value]}`) })),
        selected: preset,
        shown: t(`preferences:${PRESET_LABEL_KEYS[preset]}`),
      };
    case "trailerDelay":
      return trailerPreviews ? {
        title: t("settingsTv:playback.previewsDelay"),
        options: TV_TRAILER_PREVIEW_DELAYS.map((delay) => ({ value: String(delay), label: t(`trailerPreview:delay_${delay}`) })),
        selected: String(trailerPreviews.delay),
      } : null;
    case "stillWatchingAfter":
      return stillWatching
        ? durations(t("settingsTv:playback.stillAfter"), STILL_WATCHING_AFTER_CHOICES, stillWatching.afterMs, say, stillWatchingAfterLabel(stillWatching.afterMs))
        : null;
    case "stillWatchingCountdown":
      return stillWatching
        ? durations(t("settingsTv:playback.stillCountdown"), STILL_WATCHING_COUNTDOWN_CHOICES, stillWatching.countdownMs, say, stillWatchingCountdownLabel(stillWatching.countdownMs))
        : null;
    case "scrubOutcome":
      return scrubCountdown ? {
        title: t("settingsTv:playback.scrubEnd"),
        options: [{ value: "resume", label: t("settingsTv:playback.scrubResume") }, { value: "return", label: t("settingsTv:playback.scrubReturn") }],
        selected: scrubCountdown.outcome,
      } : null;
    case "scrubDelay":
      return scrubCountdown ? {
        title: t("settingsTv:playback.scrubDelay"),
        options: scrubCountdown.delays.map((seconds) => ({ value: String(seconds), label: t("preferences:scrubCountdownDelay", { seconds }) })),
        selected: String(scrubCountdown.delaySeconds),
      } : null;
    case "language":
      return { title: t("settingsTv:languages.interface"), options: LANGUAGES, selected: playback.interfaceLanguage };
    case "languageReset":
      return {
        title: t("settingsTv:languages.resetTitle"),
        options: playback.libraries.filter((library) => library.customized).map((library) => ({ value: library.id, label: library.name })),
        selected: "",
      };
    case "hero":
      return home ? {
        title: t("settingsTv:home.hero"),
        options: home.modes.map((mode) => ({ value: mode, label: t(`settingsTv:home.${HERO_KEYS[mode]}`) })),
        selected: home.current,
      } : null;
    case "cardSize":
      return {
        title: t("settingsTv:home.cardSize"),
        options: CARD_SIZES.map((size) => ({ value: size, label: t(`preferences:${CARD_SIZE_KEYS[size]}`) })),
        selected: source.cardSize,
      };
    case "filmMode":
      return {
        title: t("settingsTv:appearance.film"),
        options: FILM_MODES.map((mode) => ({ value: mode, label: t(`mue:film.${mode}`) })),
        selected: source.filmMode,
      };
    case "lite": {
      if (!renderTier) return null;
      const { reason, detail } = renderTier.detected;
      return {
        title: t("settingsTv:appearance.lite"),
        note: renderTier.forced
          ? t("settingsTv:appearance.liteForced")
          : t("settingsTv:appearance.litePanel", { reason: t(`preferences:${REASON_KEYS[reason] ?? "liteReasonUnknown"}`, { detail: detail ?? "" }) }),
        options: (["auto", "on", "off"] as const).map((mode) => ({ value: mode, label: t(LITE_KEYS[mode]) })),
        selected: renderTier.mode,
      };
    }
    case "pin":
      return pin?.modes.length ? {
        title: t("settingsTv:account.pin"),
        options: pin.modes.map((mode) => ({ value: mode, label: t(PIN_KEYS[mode]) })),
        selected: "",
        shown: t(pin.hasPin ? "settingsTv:on" : "settingsTv:account.pinOff"),
      } : null;
  }
}

/** Ce que dit la ligne, à droite : le choix retenu, dans les mots du volet. */
export const chosenLabel = (list: ChoiceListModel | null): string =>
  list?.options.find((option) => option.value === list.selected)?.label ?? list?.shown ?? "";
