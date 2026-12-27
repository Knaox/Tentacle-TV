/**
 * Octave (mobile) — le MODE HORS LIGNE visible partout dans Octave : une pastille de verre au-dessus de la barre. Toucher ouvre « Sur
 * cet appareil », qui dit pourquoi et permet d'en sortir. Absente sur cette page même et pour une session de profil (le hors ligne
 * est au compte de l'appareil).
 */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeInDown, FadeOutDown } from "react-native-reanimated";
import { usePathname, useRouter, type Href } from "expo-router";
import { useTranslation } from "react-i18next";
import { octavePaths } from "@tentacle-tv/shared/octave/mode";
import { Button, SkinProvider } from "@/kit";
import { HARDLY } from "@/kit/motion";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { useSelectionBarShown } from "../pages/selection/selectionBarShown";
import { useOctaveChrome } from "../shell/octaveChrome";
import { useOfflineSurface } from "./musicOfflineContext";

export const OctaveOfflinePill = memo(function OctaveOfflinePill() {
  const { t } = useTranslation("musicOffline");
  const offline = useOfflineMode();
  const surface = useOfflineSurface();
  const pathname = usePathname();
  const selecting = useSelectionBarShown();
  const router = useRouter();
  const { columnWidth, bottomInset } = useOctaveChrome();
  // Là où la page le dit déjà : « Sur cet appareil », l'accueil hors ligne (la même vue), les réglages.
  if (selecting || !offline || !surface.visible || pathname === octavePaths.home || TOLD.some((path) => pathname.startsWith(path))) return null;
  return (
    <SkinProvider>
      <View pointerEvents="box-none" style={[st.lane, { bottom: bottomInset - 14, left: columnWidth }]}>
        {/* Jamais depuis zéro : le verre d'Apple ne paraît pas s'il naît sous une vue transparente. */}
        <Animated.View entering={FadeInDown.withInitialValues({ opacity: HARDLY })} exiting={FadeOutDown.duration(140)}>
          <Button kind="glass" size="small" icon="wifi_slash-regular" hint={t("mode.pillHint")} onPress={() => router.push(octavePaths.device as Href)} style={st.pill}>{t("mode.pill")}</Button>
        </Animated.View>
      </View>
    </SkinProvider>
  );
});

const st = StyleSheet.create({
  lane: { position: "absolute", right: 0, alignItems: "center" },
  pill: { height: 42, borderRadius: 21 },
});

const TOLD = [octavePaths.device, octavePaths.account, octavePaths.settings];
