import { useCallback, useMemo, useState } from "react";
import type { NativeStackScreenProps } from "@react-navigation/native-stack";
import { SETTINGS_DEFAULT_TAB, settingsEntryKey } from "@tentacle-tv/tv-core";
import type { RootStackParamList } from "../../navigation/types";
import { useFocusStore } from "../../platform/tvos/focus/focusStore";
import { TabDestinationProvider, useActiveTabDestination, useSettingsGroups, useTabOnFocus } from "../../platform/tvos/screens/settings";
import { SettingsView } from "../../redesign/screens/settings/SettingsView";
import { SETTINGS_TABS, type SettingsTab } from "../../redesign/screens/settings/settingsTypes";
import { PLATFORM_TRAITS } from "../../platform/traits";
import { useBootSoundEnabled } from "../../lib/bootSoundSetting";
import { themeStore } from "../../lib/themeSetting";
import { useBackLayer } from "../back/BackScope";
import { useRailSetupTargets } from "../railSetup/useRailSetupTargets";
import { RedesignScreen } from "../screen/RedesignScreen";
import { useRedesignScreen } from "../screen/useRedesignScreen";
import { ChoiceModal } from "./ChoiceModal";
import { LicenseReaderModal } from "./LicenseReaderModal";
import { useHomeSettings } from "./useHomeSettings";
import { useLicensesSettings } from "./useLicensesSettings";
import { useNavigationSettings } from "./useNavigationSettings";
import { useOwnPinReturn } from "./useOwnPinReturn";
import { useProfileActions } from "./useProfileActions";
import { useRenderTierSetting } from "./useRenderTierSetting";
import { useSettingChoice } from "./useSettingChoice";
import { useSettingsModel } from "./useSettingsModel";

type Props = NativeStackScreenProps<RootStackParamList, "Settings">;

/**
 * Les réglages des deux téléviseurs : `SettingsView` dans le cadre du socle
 * (navigation, Menu, focus d'entrée et de retour).
 *
 * La rubrique est un état de l'ÉCRAN : l'arrivée focalise la rubrique affichée
 * (`tab` de la route : « Réglages de la navigation », depuis le menu d'une
 * entrée du rail), passer sur une autre la montre (`useTabOnFocus`), et Retour
 * ne remonte pas celles qu'on a parcourues — il annule d'abord un déplacement
 * en cours dans Navigation. Un choix s'ouvre dans une `Modal` (`ChoiceModal`),
 * pas dans la vue. Le focus est décidé par tv-core (`focus/settingsFocus.ts`,
 * `nav/arrange.ts`) et posé par `platform/tvos/screens/settings.tsx`.
 */
export function SettingsRedesign({ navigation, route }: Props) {
  const model = useSettingsModel();
  // Famille : le profil ouvert et ses gestes ; nul sur une TV d'avant les profils.
  const profiles = useProfileActions();
  const account = useMemo(() => ({ ...model.account, profile: profiles.profile }), [model.account, profiles.profile]);
  const [tab, setTab] = useState<SettingsTab>(route.params?.tab ?? SETTINGS_DEFAULT_TAB);
  const focus = useFocusStore();
  const nav = useNavigationSettings(focus);
  // Android TV : le mode Lite ; rien sur l'Apple TV.
  const lite = useRenderTierSetting();
  // « Son au démarrage » : là seulement où l'ouverture existe (trait `brandIntro`).
  const bootSoundEnabled = useBootSoundEnabled();
  const legal = useLicensesSettings(model.about.version);
  // Le bandeau principal de l'accueil (réglage du compte).
  const home = useHomeSettings(tab === "home");
  const choice = useSettingChoice({ model, account, home, renderTier: lite.renderTier, onOwnPin: profiles.onOwnPin, onSelectLiteMode: lite.onSelectLiteMode });
  // Au retour du pavé de son code PIN, le focus rejoint sa ligne.
  const onReturn = useOwnPinReturn(profiles.pinOpened);
  const screen = useRedesignScreen({ railKey: "Settings", entryKey: settingsEntryKey(tab), focus, onReturn });
  // Le propriétaire de la famille : sa barre, appliquée à d'autres profils de cette TV (la préconfiguration).
  const railTargets = useRailSetupTargets().targets.length;
  const onApplyNavToProfiles = useMemo(
    () => (railTargets > 0 ? () => navigation.navigate("RailSetup", { origin: "settings" }) : undefined),
    [railTargets, navigation],
  );
  // La galerie des avatars : « Changer la photo », présent seulement face à un serveur qui le permet.
  const onChangePhoto = useCallback(() => navigation.navigate("AvatarGallery"), [navigation]);
  // Retour annule d'abord un déplacement en cours dans la rubrique Navigation.
  useBackLayer("menu", nav.navigation.movingKey !== null, nav.cancelNavMove);
  useSettingsGroups(screen.focus);
  useTabOnFocus(screen.focus, tab, SETTINGS_TABS, setTab);
  const tabDestination = useActiveTabDestination(screen.focus, tab);

  return (
    <RedesignScreen screen={screen}>
      <TabDestinationProvider value={tabDestination}>
        <SettingsView
          nav={screen.nav}
          tab={tab}
          account={account}
          playback={model.playback}
          about={model.about}
          navigation={nav.navigation}
          home={home.home}
          licenses={legal.licenses}
          renderTier={lite.renderTier}
          liquidGlass={PLATFORM_TRAITS.liquidGlass}
          bootSound={PLATFORM_TRAITS.brandIntro ? bootSoundEnabled : undefined}
          onSelectTab={setTab}
          onOpen={choice.onOpen}
          onOpenLibrarySetting={choice.onOpenLibrarySetting}
          onToggle={model.toggle}
          onSelectTheme={themeStore.setTheme}
          onChangeServer={model.onChangeServer}
          onLogout={model.onLogout}
          onSwitchProfile={profiles.onSwitchProfile}
          onManageProfiles={profiles.onManageProfiles}
          onOwnPin={profiles.onOwnPin}
          onChangePhoto={onChangePhoto}
          onPressNavEntry={nav.onPressNavEntry}
          onHoldNavEntry={nav.onHoldNavEntry}
          onResetNavOrder={nav.onResetNavOrder}
          onShowAllNav={nav.onShowAllNav}
          onApplyNavToProfiles={onApplyNavToProfiles}
          onOpenLicense={legal.openLicense}
        />
      </TabDestinationProvider>
      <ChoiceModal list={choice.list} focus={screen.focus} onChoose={choice.onChoose} onClose={choice.onClose} onExited={choice.onExited} />
      <LicenseReaderModal reader={legal.reader} focus={screen.focus} onClose={legal.closeReader} />
    </RedesignScreen>
  );
}
