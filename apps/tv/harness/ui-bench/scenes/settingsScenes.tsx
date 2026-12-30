import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { DEFAULT_STILL_WATCHING_SETTINGS, uiLanguage } from "@tentacle-tv/shared";
import { SCRUB_COUNTDOWN_DELAYS } from "@tentacle-tv/tv-core";
import { LiquidGlassProvider } from "../../../src/redesign/glass/liquidGlassMode";
import { LicenseReader } from "../../../src/redesign/screens/settings/LicenseReader";
import { settingChoices } from "../../../src/redesign/screens/settings/settingsChoices";
import { SettingsView, type SettingsViewProps } from "../../../src/redesign/screens/settings/SettingsView";
import type { SettingsRenderTier } from "../../../src/redesign/screens/settings/settingsTypes";
import type { BenchData } from "../data/benchData";
import { choiceListOf, familyAccountOf, homeOf, playbackOf, settingsImages, settingsPropsOf } from "../data/settingsModels";
import type { BenchScene } from "./types";

/**
 * Les réglages, sur le vrai compte Knaoxtest : chaque rubrique dans ses états,
 * un volet ouvert, le déjumelage armé, le Liquid Glass coupé, la variante
 * Android TV. La scène s'abonne à la langue (`useTranslation`) : `lang en`
 * retraduit aussi les valeurs résolues côté banc. Les pages de l'artefact, avec
 * SES données, sont dans `lettre/reglages.tsx`.
 */

const LITE: SettingsRenderTier = { mode: "auto", tier: "lite", detected: { tier: "lite", reason: "weakCores", detail: "4 × 1,5 GHz" }, forced: false };
/** De quoi voir le bas d'une page plus haute que l'écran. */
const BOTTOM = 900;

type Make = (data: BenchData, playback: (extra?: Parameters<typeof playbackOf>[1]) => ReturnType<typeof playbackOf>, t: (key: string) => string) => Partial<SettingsViewProps>;

const FULL = { trailerPreviews: { enabled: true, sound: true, delay: 800 }, stillWatching: DEFAULT_STILL_WATCHING_SETTINGS };

const VARIANTS = {
  compte: ["Compte, sans profils", ["settings:changeServer", "settings:logout"], () => ({ tab: "account" })],
  "compte-arme": ["Déjumeler armé", ["settings:logout"], () => ({ tab: "account", armedAction: "logout" })],
  "compte-famille": ["Compte, le propriétaire d'une famille", ["settings:switchProfile", "settings:pin"], (data) => ({ tab: "account", account: familyAccountOf(data), onChangePhoto: () => undefined })],
  "compte-membre": ["Compte, un membre sans code : ni gestion, ni déjumelage", ["settings:pin"], (data) => {
    const account = familyAccountOf(data);
    return {
      tab: "account",
      account: {
        ...account,
        profile: account.profile && {
          ...account.profile, role: "Parent · famille de Damien", canManage: false, manageNeedsPin: true, canUnpair: false,
          unpairCaption: "Seul le profil de Damien peut déjumeler cette TV.", pin: { hasPin: false, modes: ["create"] },
        },
      },
    };
  }],
  lecture: ["Lecture", ["settings:preset", "settings:trailerPreviews"], (_, playback) => ({ tab: "playback", playback: playback(FULL) })],
  "lecture-bas": ["Lecture, le bas", ["settings:scrubDelay"], (_, playback) => ({ tab: "playback", playback: playback(FULL), panelScrollY: BOTTOM })],
  "lecture-personnalise": ["Lecture, réglée sur un ordinateur, aperçus et question coupés", ["settings:preset"], (_, playback) => ({
    tab: "playback",
    playback: playback({
      preset: "custom", trailerPreviews: { enabled: false, sound: true, delay: 800 }, stillWatching: { ...DEFAULT_STILL_WATCHING_SETTINGS, enabled: false },
      scrubCountdown: { outcome: "return", delaySeconds: 10, delays: SCRUB_COUNTDOWN_DELAYS },
    }),
  })],
  "lecture-android": ["Lecture, Android TV", ["settings:tunneling"], (_, playback) => ({ tab: "playback", playback: playback({ device: { tunneling: true, matchFrameRate: false }, scrubCountdown: null }) })],
  langues: ["Langues", ["settings:language", "settings:lib:0:audio"], (_, playback) => ({ tab: "languages", playback: playback() })],
  "langues-bas": ["Langues, le bas", ["settings:languageReset"], (_, playback) => ({ tab: "languages", playback: playback(), panelScrollY: BOTTOM })],
  "langues-audio": ["Langues, le volet Audio", ["settings:choice:6"], (data, playback) => ({ tab: "languages", playback: playback(), choiceList: choiceListOf(data, 0, "audio") })],
  accueil: ["Accueil", ["settings:hero", "settings:cardSize"], (data) => ({ tab: "home", home: { ...homeOf(data, "recoMovies"), trendingNow: true } })],
  "accueil-titre": ["Accueil, un titre choisi", ["settings:hero"], (data) => ({ tab: "home", home: homeOf(data, "fixed") })],
  "accueil-sans-favori": ["Accueil, aucun favori à choisir", ["settings:hero"], (data) => ({ tab: "home", home: { ...homeOf(data, "resume"), noFavorites: true } })],
  apparence: ["Apparence", ["settings:theme:lagoon", "settings:liquidGlass"], () => ({ tab: "appearance" })],
  "apparence-android": ["Apparence, Android TV", ["settings:lite"], () => ({ tab: "appearance", liquidGlass: false, bootSound: undefined, renderTier: LITE })],
  "apparence-lite": ["Apparence, le volet du mode Lite", ["settings:choice:0"], (_, playback, t) => ({
    tab: "appearance", liquidGlass: false, renderTier: LITE,
    choiceList: settingChoices("lite", { playback: playback(), renderTier: LITE, cardSize: "normal", filmMode: "blend" }, t),
  })],
  navigation: ["Navigation", ["settings:nav:0"], () => ({ tab: "navigation", onApplyNavToProfiles: () => undefined })],
  "a-propos": ["À propos", ["settings:tab:about"], () => ({ tab: "about" })],
  licences: ["Licences", ["settings:license:0"], () => ({ tab: "licenses" })],
  "licence-ouverte": ["Licences, un texte ouvert", ["settings:licenseBlock:1"], () => ({ tab: "licenses" })],
} satisfies Record<string, [string, string[], Make]>;

type Variant = keyof typeof VARIANTS;

/** De quoi remplir le lecteur : des paragraphes, comme ceux d'une licence. */
const LICENSE_BLOCKS = Array.from({ length: 14 }, (_, index) =>
  `${index}. ${"The GNU Affero General Public License is a free, copyleft license for software and other kinds of works. ".repeat(1 + (index % 3))}`);

function SettingsScene({ data, variant }: { data: BenchData; variant: Variant }) {
  const { t, i18n } = useTranslation(["settingsTv", "preferences"]);
  const language = i18n.language;
  const props = useMemo<SettingsViewProps>(() => {
    const make: Make = VARIANTS[variant][2];
    return { ...settingsPropsOf(data), ...make(data, (extra = {}) => playbackOf(data, { interfaceLanguage: uiLanguage(language), ...extra }), t) };
  }, [data, variant, language, t]);
  const view = <SettingsView {...props} />;
  if (variant !== "licence-ouverte") return view;
  return (
    <>
      {view}
      <LicenseReader reader={{ title: "GNU Affero General Public License v3", blocks: LICENSE_BLOCKS }} />
    </>
  );
}

const scene = (variant: Variant): BenchScene => ({
  id: `reglages/${variant}`,
  group: "Réglages",
  label: VARIANTS[variant][0],
  focusKeys: VARIANTS[variant][1],
  settleMs: 1200,
  images: settingsImages,
  render: (data) => <SettingsScene data={data} variant={variant} />,
});

export const SETTINGS_SCENES: BenchScene[] = [
  ...(Object.keys(VARIANTS) as Variant[]).map(scene),
  {
    ...scene("apparence"),
    id: "reglages/apparence-verre-coupe",
    label: "Apparence, Liquid Glass coupé",
    focusKeys: ["settings:liquidGlass"],
    render: (data) => <LiquidGlassProvider enabled={false}><SettingsScene data={data} variant="apparence" /></LiquidGlassProvider>,
  },
];
