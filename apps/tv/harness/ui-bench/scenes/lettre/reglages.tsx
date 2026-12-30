import { useMemo, type ReactElement, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { heroModesOffered, HERO_RECO_KINDS_CAPABILITY } from "@tentacle-tv/shared";
import { READY_THEMES, type FilmMode, type ThemeId } from "@tentacle-tv/theme";
import { SCRUB_COUNTDOWN_DELAYS } from "@tentacle-tv/tv-core";
import { settingChoices } from "../../../../src/redesign/screens/settings/settingsChoices";
import { SettingsView, type SettingsViewProps } from "../../../../src/redesign/screens/settings/SettingsView";
import type { ChoiceListModel, LibraryPrefModel, SettingKey, SettingsPlayback, SettingsTab } from "../../../../src/redesign/screens/settings/settingsTypes";
import { ThemeChoiceProvider } from "../../../../src/redesign/skin/SkinProvider";
import { DEMO_USERS, demoFace } from "../../data/demo/demoData";
import { demoNav } from "../../data/demo/demoNav";
import { licensesOf } from "../../data/settingsModels";
import type { BenchScene } from "../types";
import { ACCUEIL } from "./accueil";
import { BIBLIOTHEQUES } from "./bibliotheques";
import { ENTRER } from "./entrer";
import { FICHES } from "./fiches";
import { lettre } from "./lettreScene";

/** Les pages 56 à 63 : les réglages, avec les valeurs de l'artefact (`js/pages-reglages.js`, `PANEL`). */

const nothing = () => undefined;

const library = (id: string, name: string, audio: string): LibraryPrefModel => ({
  id, name, customized: false, values: { audio, subtitles: "Français", subtitleMode: "Forcés uniquement" },
});

const PLAYBACK: SettingsPlayback = {
  preset: "default",
  interfaceLanguage: "fr",
  libraries: [library("films", "Films", "VO (langue originale)"), library("series", "Séries", "Par défaut")],
  scrubCountdown: { outcome: "resume", delaySeconds: 5, delays: SCRUB_COUNTDOWN_DELAYS },
  trailerPreviews: { enabled: true, sound: true, delay: 800 },
  stillWatching: { enabled: true, afterMs: 7_200_000, countdownMs: 10_000 },
};

const SERVER = "https://tentacle.exemple.fr";
const HOME = { modes: heroModesOffered(new Set([HERO_RECO_KINDS_CAPABILITY])), current: "resume" as const, trendingNow: true };

const PROPS: Omit<SettingsViewProps, "tab"> = {
  nav: demoNav("Settings"),
  account: {
    name: DEMO_USERS.nora.name,
    avatarUri: demoFace("nora"),
    serverUrl: SERVER,
    deviceLabel: "Apple TV",
    photo: "change",
    profile: {
      role: "Propriétaire de la famille",
      color: "violet",
      canManage: true,
      manageNeedsPin: false,
      canUnpair: true,
      unpairCaption: "Cette TV oubliera sa famille et reviendra au jumelage.",
      pin: { hasPin: true, modes: ["change", "remove"] },
    },
  },
  playback: PLAYBACK,
  about: { version: "1.30.0", serverUrl: SERVER, userName: DEMO_USERS.nora.name, deviceLabel: "Apple TV" },
  navigation: {
    movingKey: null,
    entries: [
      { key: "Recommendations", label: "Pour vous", icon: "sparkles", hidden: false },
      { key: "Watchlist", label: "Ma liste", icon: "bookmark", hidden: false },
      { key: "Favorites", label: "Mes favoris", icon: "heart", hidden: false },
      { key: "Library_films", label: "Films", icon: "film", hidden: false },
      { key: "Library_courts", label: "Courts métrages", icon: "filmStrip", hidden: true },
      { key: "Library_series", label: "Séries", icon: "tv", hidden: false },
    ],
  },
  home: HOME,
  bootSound: true,
  onChangePhoto: nothing,
  onApplyNavToProfiles: nothing,
};

/** Une page quelconque, dans un thème : ce que fait `App.tsx`. */
function Themed({ theme = "ink", filmMode = "blend", children }: { theme?: ThemeId; filmMode?: FilmMode; children: ReactNode }) {
  const choice = useMemo(() => ({ theme: (READY_THEMES.find((ready) => ready.id === theme) ?? READY_THEMES[0]).skin, filmMode }), [theme, filmMode]);
  return <ThemeChoiceProvider choice={choice}>{children}</ThemeChoiceProvider>;
}

/** Une rubrique, avec un volet ouvert si on le demande. */
function Page({ tab, theme, open, list }: { tab: SettingsTab; theme?: ThemeId; open?: SettingKey; list?: ChoiceListModel }) {
  const { t } = useTranslation(["settingsTv", "preferences"]);
  const choiceList = open ? settingChoices(open, { playback: PLAYBACK, home: HOME, cardSize: "normal", filmMode: "blend", pin: PROPS.account.profile?.pin }, t) : list;
  return (
    <Themed theme={theme}>
      <SettingsView {...PROPS} licenses={licensesOf()} tab={tab} choiceList={choiceList} />
    </Themed>
  );
}

/** Les langues que montre l'artefact (`CH.audio`). */
const AUDIO: ChoiceListModel = {
  title: "Audio",
  selected: "VO (langue originale)",
  options: ["Par défaut", "VO (langue originale)", "Français", "Français VFF", "Français VFQ", "English", "Japonais"].map((label) => ({ value: label, label })),
};

/** L'accueil de l'artefact (page 14), pour le voir dans chaque thème. */
const homePage = ACCUEIL.find((scene) => scene.id === "lettre/accueil");

/** Trois pages d'autres axes, dans chaque thème : une page aux couleurs d'un film, une page au thème, une page nue. */
const ELSEWHERE = ["fiche-film", "films", "qui-regarde"].flatMap((id) => [...FICHES, ...BIBLIOTHEQUES, ...ENTRER].filter((scene) => scene.id === `lettre/${id}`));

const page = (id: string, label: string, focus: string | readonly string[], render: () => ReactElement): BenchScene =>
  lettre(id, label, { focus, images: [demoFace("nora")], render });

export const REGLAGES: BenchScene[] = [
  page("reglages-compte", "Compte", ["settings:tab:account", "settings:pin", "settings:logout"], () => <Page tab="account" />),
  page("reglages-lecture", "Lecture", ["settings:tab:playback", "settings:trailerPreviews"], () => <Page tab="playback" />),
  page("reglages-langues", "Langues", ["settings:tab:languages", "settings:lib:0:audio"], () => <Page tab="languages" />),
  page("reglages-accueil", "Accueil", ["settings:tab:home", "settings:hero"], () => <Page tab="home" />),
  page("reglages-apparence", "Apparence", ["settings:theme:ink", "settings:filmMode"], () => <Page tab="appearance" />),
  page("reglages-navigation", "Navigation", ["settings:tab:navigation", "settings:nav:0", "settings:nav:showAll"], () => <Page tab="navigation" />),
  page("reglages-a-propos", "À propos", "settings:tab:about", () => <Page tab="about" />),
  page("reglages-licences", "Licences", ["settings:tab:licenses", "settings:license:1"], () => <Page tab="licenses" />),
  // Un choix ouvert dans son volet, puis cette page et l'accueil dans chaque thème. Leurs références
  // (`90-*.png`) sont tirées de l'artefact par le même outil que les 68 pages.
  page("volet-film", "Le volet « Quand un film est à l'écran »", ["settings:choice:1", "settings:choice:2"], () => <Page tab="appearance" open="filmMode" />),
  page("volet-delai", "Le volet du délai avant l'aperçu", "settings:choice:0", () => <Page tab="playback" open="trailerDelay" />),
  page("volet-audio", "Le volet Audio d'une bibliothèque", "settings:choice:1", () => <Page tab="languages" list={AUDIO} />),
  ...READY_THEMES.map(({ id }) => page(`theme-${id}`, `Apparence, thème ${id}`, `settings:theme:${id}`, () => <Page tab="appearance" theme={id} />)),
  ...(homePage ? READY_THEMES.map(({ id }): BenchScene => ({
    ...homePage,
    id: `lettre/accueil-${id}`,
    label: `Accueil, thème ${id}`,
    render: (data) => <Themed theme={id}>{homePage.render(data)}</Themed>,
  })) : []),
  // « Garder mon thème » et « Prendre ses couleurs » : l'artefact les nomme sans les montrer.
  ...(homePage ? (["keep", "take"] as const).map((filmMode): BenchScene => ({
    ...homePage,
    id: `lettre/film-${filmMode}`,
    label: `Accueil, thème Mousse, « Quand un film est à l'écran » : ${filmMode}`,
    render: (data) => <Themed theme="moss" filmMode={filmMode}>{homePage.render(data)}</Themed>,
  })) : []),
  ...ELSEWHERE.flatMap((scene) => READY_THEMES.map(({ id }): BenchScene => ({
    ...scene,
    id: `${scene.id}-${id}`,
    label: `${scene.label}, thème ${id}`,
    render: (data) => <Themed theme={id}>{scene.render(data)}</Themed>,
  }))),
];
