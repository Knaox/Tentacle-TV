import { memo, useMemo, useRef } from "react";
import { ScrollView, StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { OwnPinMode } from "@tentacle-tv/tv-core";
import { TV_STAGE, type Skin } from "@tentacle-tv/theme";
import { useCardMetrics } from "../../cards/cardSizeMode";
import { FocusGroup } from "../../focus/FocusGroup";
import { FocusSection } from "../../focus/FocusSection";
import type { IconName } from "../../icons/Icon";
import { PageBody } from "../../motion/PageBody";
import { Rise, RiseGroup } from "../../motion/rise";
import { NavRail, type NavRailProps } from "../../nav/NavRail";
import { useSkin, useThemeChoice } from "../../skin/SkinProvider";
import { text } from "../../theme/tokens";
import { AboutPanel } from "./AboutPanel";
import { AccountPanel } from "./AccountPanel";
import { AppearancePanel } from "./AppearancePanel";
import { ChoiceSheet } from "./ChoiceSheet";
import { HomePanel } from "./HomePanel";
import { LanguagesPanel } from "./LanguagesPanel";
import { LicensesPanel } from "./LicensesPanel";
import { NavigationPanel } from "./NavigationPanel";
import { PlaybackPanel } from "./PlaybackPanel";
import { SettingsTabs, TAB_WIDTH, type SettingsTabItem } from "./SettingsTabs";
import type { ChoiceSource } from "./settingsChoices";
import { PanelArrival } from "./settingsParts";
import {
  SETTINGS_TABS,
  type AccountAction,
  type ChoiceListModel,
  type LibrarySettingKey,
  type SettingKey,
  type SettingsAbout,
  type SettingsAccount,
  type SettingsHome,
  type SettingsLicenses,
  type SettingsNavigation,
  type SettingsPlayback,
  type SettingsRenderTier,
  type SettingsTab,
  type SwitchKey,
} from "./settingsTypes";

/**
 * Les réglages (« Mue TV », `.split` de l'artefact) : huit rubriques à gauche,
 * et à droite, sur la page nue, une seule sorte de ligne (`list/ListRow`) — le
 * nom, une phrase au plus, la valeur. OK bascule, ou ouvre un volet où les
 * choix portent une coche. Au thème du profil : aucun film ici.
 *
 * Contrat (tout arrive résolu ; les libellés fixes sont traduits ici) :
 * - `tab` / `onSelectTab` : la rubrique est un état de l'ÉCRAN. Passer dessus la
 *   montre (l'intégration, tv-core `settingsTabOnFocus`) ; Retour quitte les
 *   réglages d'un appui, il ne remonte pas les rubriques ;
 * - `onOpen(réglage)` : ouvrir le volet d'un choix — sa liste vient de
 *   `settingsChoices.ts`, qui donne aussi la valeur que dit la ligne ;
 *   `onOpenLibrarySetting` pour les pistes d'une bibliothèque ;
 * - `onToggle(réglage, valeur)` : ce qui bascule d'un OK ;
 * - `playback.*`, `home`, `renderTier`, `bootSound`, `liquidGlass` : absents ou
 *   faux, la ligne ne paraît pas (serveur, plateforme) ;
 * - `choiceList` : le volet ouvert, au banc (l'app le monte dans sa `Modal`).
 *
 * Clés de focus : `settings:tab:<rubrique>` ; une ligne, `settings:<réglage>`
 * (`SettingKey`, `SwitchKey`) ; `settings:switchProfile`, `:manageProfiles`,
 * `:avatar`, `:changeServer`, `:logout` ; `settings:theme:<id>` ;
 * `settings:lib:<i>:<audio|subtitles|subtitleMode>` ; `settings:nav:<case>`,
 * `settings:nav:applyProfiles`, `:resetOrder`, `:showAll` ; `settings:license:<i>`,
 * `settings:licenseBlock:<i>` ; `settings:choice:<i>` (le volet). Groupes :
 * `settings:tabs` (la colonne) et `settings:panel` — GAUCHE depuis le panneau
 * revient à la rubrique affichée, DROITE y rentre là où on l'avait laissé.
 */
export interface SettingsViewProps {
  nav: NavRailProps;
  tab: SettingsTab;
  account: SettingsAccount;
  playback: SettingsPlayback;
  about: SettingsAbout;
  navigation?: SettingsNavigation | null;
  home?: SettingsHome | null;
  licenses?: SettingsLicenses | null;
  /** Le mode Lite (Android TV). */
  renderTier?: SettingsRenderTier | null;
  /** Faux : le réglage Liquid Glass n'existe pas sur cette plateforme. */
  liquidGlass?: boolean;
  /** « Son au démarrage » ; absent : cette TV n'a pas d'ouverture. */
  bootSound?: boolean;
  choiceList?: ChoiceListModel | null;
  /** Une action du compte déjà armée à l'ouverture (banc). */
  armedAction?: AccountAction | null;
  /** Le défilement du panneau à l'ouverture (banc). */
  panelScrollY?: number;
  onSelectTab?: (tab: SettingsTab) => void;
  onOpen?: (setting: SettingKey) => void;
  onOpenLibrarySetting?: (libraryId: string, key: LibrarySettingKey) => void;
  onToggle?: (setting: SwitchKey, next: boolean) => void;
  onSelectTheme?: (theme: Skin) => void;
  onChangeServer?: () => void;
  onLogout?: () => void;
  onSwitchProfile?: () => void;
  onManageProfiles?: () => void;
  onOwnPin?: (mode: OwnPinMode) => void;
  onChangePhoto?: () => void;
  /** OK sur une entrée de la barre ; OK maintenu. */
  onPressNavEntry?: (key: string) => void;
  onHoldNavEntry?: (key: string) => void;
  onResetNavOrder?: () => void;
  onShowAllNav?: () => void;
  /** Le propriétaire de la famille : « Appliquer à d'autres profils » (absent : le bouton ne paraît pas). */
  onApplyNavToProfiles?: () => void;
  onChoose?: (value: string) => void;
  onOpenLicense?: (index: number) => void;
}

const TAB_ICONS: Readonly<Record<SettingsTab, IconName>> = {
  account: "user", playback: "playOutline", languages: "translate", home: "home", appearance: "palette", navigation: "rows", about: "info", licenses: "file",
};

export const SettingsView = memo(function SettingsView(props: SettingsViewProps) {
  const { nav, tab, account, playback, home, renderTier, choiceList } = props;
  const { t } = useTranslation("settingsTv");
  const skin = useSkin();
  const cardSize = useCardMetrics().size;
  const { filmMode } = useThemeChoice();
  const pin = account.profile?.pin;
  const source = useMemo<ChoiceSource>(() => ({ playback, home, renderTier, pin, cardSize, filmMode }), [playback, home, renderTier, pin, cardSize, filmMode]);
  const tabs = useMemo<SettingsTabItem[]>(() => SETTINGS_TABS.map((key) => ({ key, label: t(`tabs.${key}`), icon: TAB_ICONS[key] })), [t]);

  // Dès qu'on a changé de rubrique, chaque panneau arrive pour lui-même ; le premier, avec la page.
  const arrived = useRef(tab);
  const changed = useRef(false);
  if (tab !== arrived.current) changed.current = true;

  return (
    <View style={[styles.root, { backgroundColor: skin.bg }]}>
      <PageBody pushed={nav.expanded}>
        <RiseGroup>
          <Rise index={0} style={styles.title}><Text style={[text.d2, { color: skin.ink }]}>{t("title")}</Text></Rise>
          <FocusGroup focusKey="settings:tabs" style={styles.tabs}>
            <SettingsTabs items={tabs} active={tab} onSelect={props.onSelectTab} />
          </FocusGroup>
          <FocusGroup focusKey="settings:panel" style={styles.panel}>
            <ScrollView key={tab} contentOffset={{ x: 0, y: props.panelScrollY ?? 0 }} contentContainerStyle={styles.scroll} showsVerticalScrollIndicator={false}>
              {/* Une LISTE de lignes : HAUT / BAS à la ligne voisine, au plus proche. */}
              <FocusSection focusKey="settings:lines" list>
                <PanelArrival changed={changed.current}><Panel {...props} source={source} /></PanelArrival>
              </FocusSection>
            </ScrollView>
          </FocusGroup>
        </RiseGroup>
      </PageBody>
      <NavRail {...nav} />
      {choiceList ? <ChoiceSheet list={choiceList} onChoose={props.onChoose} /> : null}
    </View>
  );
});

/** Le panneau de la rubrique affichée : un seul existe à la fois. */
function Panel({ source, ...props }: SettingsViewProps & { source: ChoiceSource }) {
  const { onOpen, onToggle } = props;
  switch (props.tab) {
    case "account":
      return (
        <AccountPanel
          account={props.account}
          source={source}
          initialArmed={props.armedAction}
          onOpen={onOpen}
          onChangeServer={props.onChangeServer}
          onLogout={props.onLogout}
          onSwitchProfile={props.onSwitchProfile}
          onManageProfiles={props.onManageProfiles}
          onOwnPin={props.onOwnPin}
          onChangePhoto={props.onChangePhoto}
        />
      );
    case "playback":
      return <PlaybackPanel source={source} onOpen={onOpen} onToggle={onToggle} />;
    case "languages":
      return <LanguagesPanel source={source} onOpen={onOpen} onOpenLibrary={props.onOpenLibrarySetting} />;
    case "home":
      return <HomePanel source={source} onOpen={onOpen} onToggle={onToggle} />;
    case "appearance":
      return (
        <AppearancePanel source={source} liquidGlass={props.liquidGlass} bootSound={props.bootSound} onOpen={onOpen} onToggle={onToggle} onSelectTheme={props.onSelectTheme} />
      );
    case "navigation":
      return props.navigation ? (
        <NavigationPanel
          navigation={props.navigation}
          onPressEntry={props.onPressNavEntry}
          onHoldEntry={props.onHoldNavEntry}
          onResetOrder={props.onResetNavOrder}
          onShowAll={props.onShowAllNav}
          onApplyToProfiles={props.onApplyNavToProfiles}
        />
      ) : null;
    case "about":
      return <AboutPanel about={props.about} />;
    case "licenses":
      return props.licenses ? <LicensesPanel licenses={props.licenses} onOpen={props.onOpenLicense} /> : null;
  }
}

/** Les deux colonnes de l'artefact (`.split`) : 430, 72 d'écart, puis le reste de la page. */
const LEFT = TV_STAGE.contentLeft;
const TOP = 84;
/** « Réglages » (62 × 0,98) et sa marge de 26. */
const TITLE_HEIGHT = 86.76;
const PANEL_LEFT = LEFT + TAB_WIDTH + 72;
/** Le panneau va jusqu'à la marge de droite (96) ; ses lignes s'arrêtent avant (`settingsParts`, `LINES_WIDTH`). */
const PANEL_WIDTH = 1920 - 96 - PANEL_LEFT;
const BLEED = 6;

const styles = StyleSheet.create({
  root: { flex: 1 },
  title: { position: "absolute", left: LEFT + 26, top: TOP },
  tabs: { position: "absolute", left: LEFT, top: TOP + TITLE_HEIGHT },
  panel: { position: "absolute", left: PANEL_LEFT, top: 0, bottom: 0, width: PANEL_WIDTH, overflow: "hidden" },
  scroll: { paddingHorizontal: BLEED, paddingTop: TOP, paddingBottom: 90 },
});
