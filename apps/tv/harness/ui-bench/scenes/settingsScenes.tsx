import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { DEFAULT_STILL_WATCHING_SETTINGS, uiLanguage } from "@tentacle-tv/shared";
import { LiquidGlassProvider } from "../../../src/redesign/glass/liquidGlassMode";
import { SettingsView, type SettingsViewProps } from "../../../src/redesign/screens/settings/SettingsView";
import { SCRUB_COUNTDOWN_DELAYS } from "@tentacle-tv/tv-core";
import type { BenchData } from "../data/benchData";
import { choiceListOf, familyAccountOf, homeOf, licensesOf, playbackOf, settingsImages, settingsPropsOf } from "../data/settingsModels";
import { LicenseReader } from "../../../src/redesign/screens/settings/LicenseReader";
import type { BenchScene } from "./types";

/**
 * Les réglages, sur le vrai compte Knaoxtest : chaque onglet, la liste de
 * choix ouverte, la déconnexion armée, le Liquid Glass coupé, la variante
 * Android TV. La scène s'abonne à la langue (`useTranslation`) : `lang en`
 * retraduit aussi les valeurs résolues côté banc.
 */

type Variant =
  | "account"
  | "family"
  | "familyArmed"
  | "previews"
  | "licenses"
  | "licenseReader"
  | "armed"
  | "playback"
  | "custom"
  | "fastForward"
  | "fastForwardResume"
  | "stillWatching"
  | "stillWatchingCustom"
  | "stillWatchingOff"
  | "libraries"
  | "choices"
  | "android"
  | "appearance"
  | "glassOff"
  | "home"
  | "homeFixed"
  | "homeOldServer"
  | "about";

/** Le défilement qui amène les préférences de bibliothèque à l'écran. */
const LIBRARIES_SCROLL = 1060;
/** Celui qui amène la section « Avance rapide » à l'écran. */
const FAST_FORWARD_SCROLL = 300;
/** Celui qui amène la section « Vous regardez encore ? » à l'écran. */
const STILL_WATCHING_SCROLL = 700;

function propsFor(data: BenchData, variant: Variant, language: string): SettingsViewProps {
  const base = settingsPropsOf(data);
  const playback = (extra: Parameters<typeof playbackOf>[1] = {}) =>
    playbackOf(data, { interfaceLanguage: uiLanguage(language), ...extra });
  switch (variant) {
    case "family":
      return { ...base, account: familyAccountOf(data), onChangePhoto: () => undefined };
    case "familyArmed":
      return { ...base, account: familyAccountOf(data), onChangePhoto: () => undefined, armedAction: "logout" };
    case "previews":
      return {
        ...base, tab: "playback", panelScrollY: STILL_WATCHING_SCROLL,
        playback: playback({ trailerPreviews: { enabled: true, sound: true, delay: 800 } }),
      };
    case "licenses":
    case "licenseReader":
      return { ...base, tab: "licenses", licenses: licensesOf() };
    case "armed":
      return { ...base, armedAction: "logout" };
    case "playback":
      return { ...base, tab: "playback", playback: playback() };
    case "custom":
      return { ...base, tab: "playback", playback: playback({ preset: "custom" }) };
    case "fastForward":
      return { ...base, tab: "playback", playback: playback(), panelScrollY: FAST_FORWARD_SCROLL };
    case "fastForwardResume":
      return {
        ...base, tab: "playback", panelScrollY: FAST_FORWARD_SCROLL,
        playback: playback({ scrubCountdown: { outcome: "resume", delaySeconds: 10, delays: SCRUB_COUNTDOWN_DELAYS } }),
      };
    case "stillWatching":
      return { ...base, tab: "playback", panelScrollY: STILL_WATCHING_SCROLL, playback: playback({ stillWatching: DEFAULT_STILL_WATCHING_SETTINGS }) };
    case "stillWatchingCustom":
      return {
        ...base, tab: "playback", panelScrollY: STILL_WATCHING_SCROLL,
        playback: playback({ stillWatching: { enabled: true, afterMs: 10_800_000, countdownMs: 60_000 } }),
      };
    case "stillWatchingOff":
      return {
        ...base, tab: "playback", panelScrollY: STILL_WATCHING_SCROLL,
        playback: playback({ stillWatching: { ...DEFAULT_STILL_WATCHING_SETTINGS, enabled: false } }),
      };
    case "libraries":
      return { ...base, tab: "playback", playback: playback(), panelScrollY: LIBRARIES_SCROLL };
    case "choices":
      return { ...base, tab: "playback", playback: playback(), panelScrollY: LIBRARIES_SCROLL, choiceList: choiceListOf(data, 0, "audio") };
    case "android":
      return { ...base, tab: "playback", panelScrollY: 372, playback: playback({ device: { tunneling: true, matchFrameRate: false }, scrubCountdown: null }) };
    case "appearance":
    case "glassOff":
      return { ...base, tab: "appearance" };
    case "home":
      return { ...base, tab: "home", home: homeOf(data, "recoMovies") };
    case "homeFixed":
      return { ...base, tab: "home", home: homeOf(data, "fixed") };
    case "homeOldServer":
      return { ...base, tab: "home", home: homeOf(data, "reco", { kinds: false }) };
    case "about":
      return { ...base, tab: "about" };
    default:
      return base;
  }
}

/** De quoi remplir le lecteur : des paragraphes, comme ceux d'une licence. */
const LICENSE_BLOCKS = Array.from({ length: 14 }, (_, index) =>
  `${index}. ${"The GNU Affero General Public License is a free, copyleft license for software and other kinds of works. ".repeat(1 + (index % 3))}`);

function SettingsScene({ data, variant }: { data: BenchData; variant: Variant }) {
  const { i18n } = useTranslation();
  const language = i18n.language;
  const props = useMemo(() => propsFor(data, variant, language), [data, variant, language]);
  const view = <SettingsView {...props} />;
  if (variant === "licenseReader") {
    return (
      <>
        {view}
        <LicenseReader reader={{ title: "GNU Affero General Public License v3", blocks: LICENSE_BLOCKS }} />
      </>
    );
  }
  // Le verre coupé : la scène force le fournisseur, comme l'app le fera
  // depuis la clé `tentacle_liquid_glass`.
  return variant === "glassOff" ? <LiquidGlassProvider enabled={false}>{view}</LiquidGlassProvider> : view;
}

const scene = (id: string, label: string, variant: Variant, focusKeys: string[], settleMs = 1100): BenchScene => ({
  id: `reglages/${id}`,
  group: "Réglages",
  label,
  focusKeys,
  settleMs,
  images: settingsImages,
  render: (data) => <SettingsScene data={data} variant={variant} />,
});

export const SETTINGS_SCENES: BenchScene[] = [
  scene("compte", "Compte", "account", ["settings:tab:account", "settings:changeServer", "settings:logout"]),
  scene("deconnexion-armee", "Déjumeler armé", "armed", ["settings:logout"]),
  scene("lecture", "Lecture", "playback", ["settings:tab:playback", "settings:preset:default", "settings:preset:automatic", "settings:lang:en"]),
  scene("lecture-personnalise", "Lecture — mode personnalisé", "custom", ["settings:preset:custom", "settings:preset:manual"]),
  scene("lecture-avance-rapide", "Lecture — avance rapide (défaut : revenir, 5 s)", "fastForward", ["settings:scrubOutcome:return", "settings:scrubOutcome:resume", "settings:scrubDelay:15"]),
  scene("lecture-avance-rapide-reprendre", "Lecture — avance rapide : reprendre, 10 s", "fastForwardResume", ["settings:scrubOutcome:resume", "settings:scrubDelay:10"]),
  scene("lecture-regardez-encore", "Lecture — « Vous regardez encore ? » (défaut : 1 h 30, 10 s)", "stillWatching", ["settings:stillWatching", "settings:stillWatchingAfter:5400000", "settings:stillWatchingCountdown:10000"]),
  scene("lecture-regardez-encore-regle", "Lecture — « Vous regardez encore ? » : 3 h, 1 minute", "stillWatchingCustom", ["settings:stillWatchingAfter:10800000", "settings:stillWatchingCountdown:60000"]),
  scene("lecture-regardez-encore-coupe", "Lecture — « Vous regardez encore ? » coupé", "stillWatchingOff", ["settings:stillWatching"]),
  scene("lecture-bibliotheques", "Lecture — bibliothèques", "libraries", ["settings:lib:0:audio", "settings:lib:0:reset", "settings:lib:1:subtitles"]),
  scene("liste-de-choix", "Liste de choix ouverte", "choices", ["settings:choice:6", "settings:choice:0"], 1300),
  scene("lecture-android", "Lecture — Android TV", "android", ["settings:tunneling", "settings:matchFrameRate"]),
  scene("apparence", "Apparence — Liquid Glass", "appearance", ["settings:tab:appearance", "settings:liquidGlass"]),
  scene("apparence-verre-coupe", "Apparence — Liquid Glass coupé", "glassOff", ["settings:liquidGlass", "settings:tab:appearance"]),
  scene("personnalisation", "Personnalisation — Pour vous, Films", "home", ["settings:tab:home", "settings:hero:recoMovies", "settings:hero:recoSeries"]),
  scene("personnalisation-titre", "Personnalisation — un titre choisi", "homeFixed", ["settings:hero:fixed", "settings:hero:changeFixed"]),
  scene("personnalisation-serveur-ancien", "Personnalisation — serveur sans Films/Séries", "homeOldServer", ["settings:hero:reco"]),
  scene("a-propos", "À propos", "about", ["settings:tab:about"]),
  scene("compte-famille", "Compte — le propriétaire d'une famille", "family", ["settings:switchProfile", "settings:pin:change"]),
  scene("compte-famille-arme", "Compte — famille, déjumelage armé", "familyArmed", ["settings:logout"]),
  scene("lecture-apercus", "Lecture — aperçus de bande-annonce", "previews", ["settings:trailerPreviews", "settings:trailerPreviewDelay:800"]),
  scene("licences", "Licences", "licenses", ["settings:license:0", "settings:tab:licenses"]),
  scene("licence-ouverte", "Licences — un texte ouvert", "licenseReader", ["settings:licenseBlock:1"], 1300),
];
