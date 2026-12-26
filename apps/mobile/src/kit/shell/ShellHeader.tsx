/**
 * En haut d'un onglet, sur téléphone : films ou musique à gauche, la cloche à droite. Il flotte sur la
 * page ; un voile de sa couleur ne paraît que quand elle passe dessous, jamais sur l'image d'une scène : en clair, ce
 * serait du blanc sur du sombre. Ses petits verres sont sombres sur l'image et clairs sur la page. Hors ligne et en économie, la
 * pastille d'état prend le milieu. « Mes contenus » et le profil y restent tant que « Moi » n'est pas refait.
 */
import { memo, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";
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
import { useProfileSwitchOffered } from "@/profileSwitch/profileSwitchEntry";
import { Glass } from "../components/Glass";
import { AppThemeContext, buildAppTheme, useTheme } from "@/theme";
import { SkinFade } from "../components/SkinGradient";
import { clamp } from "../motion/springConfig";
import { ModeSwitch, useMusicOffered } from "./ModeSwitch";
import { NO_SCENE, SkinProvider } from "../theme";
import { useInkOver, useOwnPage, type PageUnder } from "./pageUnder";
import { HEADER, headerFootprint } from "./useShellInsets";

/** Où le voile commence, et sur quelle distance il se pose. */
const VEIL_FROM = 8;
const VEIL_SPAN = 60;

export const ShellHeader = memo(function ShellHeader() {
  const theme = useTheme();
  const page = useOwnPage();
  const over = useInkOver(page, useSafeAreaInsets().top + HEADER.height / 2 + 4) === "light" && theme.scheme === "light";
  // Les pièces d'aujourd'hui lisent le thème de l'app, celles du kit la peau : les deux passent au sombre ensemble.
  const dark = useMemo(() => (theme.scheme === "light" ? buildAppTheme("dark") : theme), [theme]);
  return (
    <SkinProvider mode={over ? "dark" : theme.scheme}>
      <HeaderVeil page={page} light={theme.scheme === "light"} />
      <AppThemeContext.Provider value={over ? dark : theme}><HeaderPieces /></AppThemeContext.Provider>
    </SkinProvider>
  );
});

/** Le voile est à la couleur de la PAGE. En clair il ne vient qu'avec elle ; en sombre elle a le ton du bas de l'image. */
function HeaderVeil({ page: { scrollY, edge }, light }: { page: PageUnder; light: boolean }) {
  const height = headerFootprint(useSafeAreaInsets().top, false);
  const veil = useAnimatedStyle(() => {
    const from = !light || edge.value.at === NO_SCENE ? VEIL_FROM : edge.value.at - height;
    return { opacity: clamp((scrollY.value - from) / VEIL_SPAN) };
  }, [scrollY, edge, height, light]);
  return (
    <Animated.View pointerEvents="none" style={[st.veil, { height: height + 26 }, veil]}>
      <SkinFade role="bg" alphas={VEIL_ALPHAS} at={VEIL_AT} style={StyleSheet.absoluteFill} />
    </Animated.View>
  );
}

const HeaderPieces = memo(function HeaderPieces() {
  const safe = useSafeAreaInsets();
  const height = headerFootprint(safe.top, false);
  const { state } = useConnectivity();
  const offline = state === "offline-auto" || state === "offline-manual";
  const localNav = useOfflineMode();
  const saver = useDataSaverActive();
  const family = useProfileSwitchOffered() && !localNav;
  const music = useMusicOffered("films");

  return (
    <View pointerEvents="box-none" style={[st.wrap, { height }]}>
      <View pointerEvents="box-none" style={[st.row, { paddingTop: height - HEADER.height - HEADER.foot }]}>
        {music ? <ModeSwitch mode="films" /> : <TentacleLogo size={34} />}
        {family ? <ProfileChip compact /> : null}
        {offline ? <ConnectivityPill variant="header" /> : saver ? <DataSaverPill /> : null}
        <View style={st.grow} pointerEvents="none" />
        <View style={st.actions}>
          <Glass radius={HEADER.height / 2} />
          {localNav ? (
            <View style={st.action}><OnDeviceHeaderButton /></View>
          ) : (
            <>
              <View style={st.action}><HeaderContentMenu anchorTop={height} /></View>
              <View style={st.action}><NotificationBell /></View>
            </>
          )}
        </View>
      </View>
      <ChromeVeilLayer />
    </View>
  );
});

const VEIL_ALPHAS = [1, 0.96, 0] as const;
const VEIL_AT = [0, 0.66, 1] as const;

const st = StyleSheet.create({
  wrap: { position: "absolute", top: 0, left: 0, right: 0, zIndex: 20 },
  veil: { position: "absolute", top: 0, left: 0, right: 0, zIndex: 20 },
  row: { flexDirection: "row", alignItems: "center", gap: 10, paddingHorizontal: 16 },
  grow: { flex: 1 },
  actions: { flexDirection: "row", height: HEADER.height, borderRadius: HEADER.height / 2, paddingHorizontal: 4 },
  action: { width: HEADER.height, height: HEADER.height, alignItems: "center", justifyContent: "center" },
});
