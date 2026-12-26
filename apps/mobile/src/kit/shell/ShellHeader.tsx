/**
 * En haut d'un onglet, sur téléphone : films ou musique à gauche, la cloche à droite. Il flotte sur la
 * page ; un voile de sa couleur ne paraît que quand elle passe dessous. Hors ligne et en économie, la
 * pastille d'état prend le milieu. « Mes contenus » et le profil y restent tant que « Moi » n'est pas refait.
 */
import { memo } from "react";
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
import { SkinFade } from "../components/SkinGradient";
import { clamp } from "../motion/springConfig";
import { ModeSwitch, useMusicOffered } from "./ModeSwitch";
import { useShellMotion } from "./ShellMotion";
import { HEADER, headerFootprint } from "./useShellInsets";

/** Où le voile commence, et sur quelle distance il se pose. */
const VEIL_FROM = 8;
const VEIL_SPAN = 60;

export const ShellHeader = memo(function ShellHeader() {
  const safe = useSafeAreaInsets();
  const height = headerFootprint(safe.top, false);
  const { state } = useConnectivity();
  const offline = state === "offline-auto" || state === "offline-manual";
  const localNav = useOfflineMode();
  const saver = useDataSaverActive();
  const family = useProfileSwitchOffered() && !localNav;
  const music = useMusicOffered("films");
  const scrollY = useShellMotion()?.scrollY;
  const veil = useAnimatedStyle(() => ({ opacity: scrollY ? clamp((scrollY.value - VEIL_FROM) / VEIL_SPAN) : 0 }), [scrollY]);

  return (
    <View pointerEvents="box-none" style={[st.wrap, { height }]}>
      <Animated.View pointerEvents="none" style={[st.veil, { height: height + 26 }, veil]}>
        <SkinFade role="bg" alphas={VEIL_ALPHAS} at={VEIL_AT} style={StyleSheet.absoluteFill} />
      </Animated.View>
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
  veil: { position: "absolute", top: 0, left: 0, right: 0 },
  row: { flexDirection: "row", alignItems: "center", gap: 10, paddingHorizontal: 16 },
  grow: { flex: 1 },
  actions: { flexDirection: "row", height: HEADER.height, borderRadius: HEADER.height / 2, paddingHorizontal: 4 },
  action: { width: HEADER.height, height: HEADER.height, alignItems: "center", justifyContent: "center" },
});
