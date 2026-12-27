/**
 * En haut d'un onglet, sur téléphone : films ou musique à gauche, la cloche à droite. Il flotte sur la
 * page ; un voile de sa couleur ne paraît que quand elle passe dessous, jamais sur l'image d'une scène : en clair, ce
 * serait du blanc sur du sombre. Ses petits verres sont sombres sur l'image et clairs sur la page. Hors ligne et en économie, la
 * pastille d'état prend le milieu. « Mes contenus » et le profil y restent tant que « Moi » n'est pas refait.
 */
import { memo, useMemo, useRef, type ComponentType } from "react";
import { useSegments } from "expo-router";
import { StyleSheet, View } from "react-native";
import { useDerivedValue } from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useFunctionHere } from "@tentacle-tv/api-client";
import { ChromeVeilLayer } from "@/components/navigation/ChromeVeilLayer";
import { HeaderContentMenu } from "@/components/header/HeaderContentMenu";
import { ProfileChip } from "@/components/header/ProfileChip";
import { NotificationBell } from "@/components/NotificationBell";
import { TentacleLogo } from "@/components/TentacleLogo";
import { ConnectivityPill } from "@/offline/ConnectivityPill";
import { DataSaverPill } from "@/offline/DataSaverPill";
import { OnDeviceHeaderButton } from "@/offline/entry/OnDeviceHeaderButton";
import { useConnectivity } from "@/offline/useConnectivity";
import { useDataSaverActive } from "@/offline/useDataSaver";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { useOfflineVisibility } from "@/hooks/offline/useOfflineVisibility";
import { useProfileSwitchOffered } from "@/profileSwitch/profileSwitchEntry";
import { CountBadge } from "../components/Badge";
import { Glass } from "../components/Glass";
import { Press } from "../components/Press";
import { Icon } from "../icons/Icon";
import { AppThemeContext, buildAppTheme, useTheme } from "@/theme";
import { ModeSwitch, useMusicOffered } from "./ModeSwitch";
import { useAsLastTime } from "./useAsLastTime";
import { SkinProvider } from "../theme";
import { HeaderVeil } from "./HeaderVeil";
import { useInkLead, useOwnPage } from "./pageUnder";
import { useShell } from "./shellStore";
import { HEADER, headerFootprint } from "./useShellInsets";

interface ShellHeaderProps {
  /** L'en-tête à soi d'un onglet, par son nom : il remplace le commutateur, la cloche et le reste. */
  pieces?: Readonly<Record<string, ComponentType>>;
}

export const ShellHeader = memo(function ShellHeader({ pieces }: ShellHeaderProps) {
  const tab = useTabName();
  const Own = (tab && pieces?.[tab]) || HeaderPieces;
  const theme = useTheme();
  const face = useShell((s) => (tab ? s.faces[tab] : undefined));
  const page = useOwnPage();
  const { scheme } = theme;
  const { ink, shown } = useInkLead(page, useSafeAreaInsets().top + HEADER.height / 2 + 4);
  const over = ink === "light" && scheme === "light";
  // L'encre et les fonds passent AVEC le défilement ; le verre d'Apple et les pièces d'hier, au rendu qui suit.
  const lead = useDerivedValue(() => (shown.value === "light" ? "dark" as const : scheme), [shown, scheme]);
  // Les pièces d'aujourd'hui lisent le thème de l'app, celles du kit la peau : les deux passent au sombre ensemble.
  const dark = useMemo(() => (theme.scheme === "light" ? buildAppTheme("dark") : theme), [theme]);
  return (
    <>
      <SkinProvider face={face}><HeaderVeil page={page} /></SkinProvider>
      <SkinProvider mode={over ? "dark" : scheme} lead={lead}>
        <AppThemeContext.Provider value={over ? dark : theme}><Own /></AppThemeContext.Provider>
      </SkinProvider>
    </>
  );
});

/** L'onglet regardé, d'après la route ; `index` : l'accueil. */
function useTabName(): string | null {
  const segments = useSegments() as string[];
  const [group, tab] = segments;
  const known = useRef<string | null>(null);
  // Une page ouverte par-dessus : l'en-tête, qui recule avec l'onglet, garde le sien.
  if (group === "(tabs)") known.current = tab ?? "index";
  return known.current;
}

const HeaderPieces = memo(function HeaderPieces() {
  const safe = useSafeAreaInsets();
  const height = headerFootprint(safe.top, false);
  const { state } = useConnectivity();
  const offline = state === "offline-auto" || state === "offline-manual";
  const localNav = useOfflineMode();
  const saver = useDataSaverActive();
  const family = useAsLastTime("profiles", useProfileSwitchOffered(), localNav ? false : undefined) && !localNav;
  const music = useMusicOffered("films");
  // Connexion directe : pas de notifications, donc ni cloche, ni place vide.
  const inbox = useFunctionHere("notifications.inbox");
  // Hors ligne, le verre ne tient que le bouton « Sur cet appareil » : sans lui, pas de pastille vide.
  const { visible: onDevice } = useOfflineVisibility();

  return (
    <View pointerEvents="box-none" style={[st.wrap, { height }]}>
      <View pointerEvents="box-none" style={[st.row, { paddingTop: height - HEADER.height - HEADER.foot }]}>
        {music ? <ModeSwitch mode="films" /> : <TentacleLogo size={34} />}
        {family ? <ProfileChip compact /> : null}
        {offline ? <ConnectivityPill variant="header" /> : saver ? <DataSaverPill /> : null}
        <View style={st.grow} pointerEvents="none" />
        {localNav && !onDevice ? null : (
          <View style={st.actions}>
            <Glass radius={HEADER.height / 2} />
            {localNav ? (
              <View style={st.action}><OnDeviceHeaderButton /></View>
            ) : (
              <>
                <View style={st.action}><HeaderContentMenu anchorTop={height} /></View>
                {inbox ? <View style={st.action}><NotificationBell trigger={bell} /></View> : null}
              </>
            )}
          </View>
        )}
      </View>
      <ChromeVeilLayer />
    </View>
  );
});

const bell = (show: () => void, unread: number, label: string) => (
  <Press label={label} onPress={show} style={st.bell}>
    <Icon name="bell-regular" size={23} />
    {unread > 0 ? <CountBadge count={unread} style={st.unread} /> : null}
  </Press>
);

const st = StyleSheet.create({
  bell: { width: HEADER.height, height: HEADER.height, alignItems: "center", justifyContent: "center" },
  unread: { position: "absolute", top: 2, right: 1 },
  wrap: { position: "absolute", top: 0, left: 0, right: 0, zIndex: 20 },
  row: { flexDirection: "row", alignItems: "center", gap: 10, paddingHorizontal: 16 },
  grow: { flex: 1 },
  actions: { flexDirection: "row", height: HEADER.height, borderRadius: HEADER.height / 2, paddingHorizontal: 4 },
  action: { width: HEADER.height, height: HEADER.height, alignItems: "center", justifyContent: "center" },
});
