/**
 * Octave (mobile) — la COQUILLE du mode : la pile des pages (`children`), les
 * recouvrements et fournisseurs des axes (registre). La barre, la colonne et la
 * place du mini-lecteur sont celles de l'APP (`kit/shell`) : Octave lui dit ses
 * onglets (`MusicShellBinding`) ; sur tablette, la musique a son pied ici (`MusicDock`). Publie ce qu'elles occupent
 * (`OctaveChromeContext`) et garde la page affichée pour le prochain lancement.
 */

import { useEffect, useMemo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useGlobalSearchParams, usePathname } from "expo-router";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { markBoot } from "@/bootIntro/bootTimeline";
import { useResponsive } from "@/theme";
import { rememberOctavePath } from "../cache/octavePageStore";
import { markOctaveReached } from "../launch/octaveLaunch";
import { octaveOverlays, octaveProviders } from "../registry/octaveRegistry";
import { OctaveRequires } from "../registry/OctaveRequires";
import { useOctaveColors } from "../theme/octaveColors";
import { barBottom, BAR } from "@/kit/shell/barGeometry";
import { useShell } from "@/kit/shell/shellStore";
import { useShellInsets } from "@/kit/shell/useShellInsets";
import { DOCK, MusicDock } from "../player/dock/MusicDock";
import { MusicShellBinding } from "./MusicShellBinding";
import { OctaveChromeContext, type OctaveChrome } from "./octaveChrome";
import { useOctaveAndroidBack } from "./useOctaveAndroidBack";

/** Garde l'adresse affichée (la question d'une recherche comprise, `?q=`). */
function usePageMemory(): void {
  const pathname = usePathname();
  const { q } = useGlobalSearchParams<{ q?: string }>();
  const query = typeof q === "string" && q ? `?q=${encodeURIComponent(q)}` : "";
  useEffect(() => {
    rememberOctavePath(`${pathname}${query}`);
  }, [pathname, query]);
}

function withProviders(children: ReactNode): ReactNode {
  return octaveProviders.reduceRight<ReactNode>((inner, Provider) => <Provider>{inner}</Provider>, children);
}

export function OctaveShell({ children }: { children: ReactNode }) {
  const { isTablet } = useResponsive();
  const colors = useOctaveColors();
  const safe = useSafeAreaInsets();
  const insets = useShellInsets();
  const miniShown = useShell((s) => s.miniShown);
  usePageMemory();
  useOctaveAndroidBack();
  useEffect(() => {
    markOctaveReached();
    markBoot("octaveShell");
  }, []);

  const chrome = useMemo<OctaveChrome>(() => ({
    layout: isTablet ? "tablet" : "phone",
    sidebarWidth: insets.left,
    tabBarHeight: isTablet ? 0 : barBottom(safe.bottom) + BAR.height,
    // Sur tablette, la musique a son pied sous les pages (hors d'Octave, elle est dans la colonne).
    miniPlayerHeight: miniShown ? (isTablet ? DOCK.height : BAR.miniHeight) : 0,
    bottomInset: insets.bottom + (isTablet && miniShown ? DOCK.height : 0),
  }), [isTablet, insets.left, insets.bottom, safe.bottom, miniShown]);

  return (
    <OctaveChromeContext.Provider value={chrome}>
      {withProviders(
        <View style={[styles.root, { backgroundColor: colors.ink }]}>
          <View style={[styles.pages, { marginLeft: insets.left }]}>{children}</View>
          <MusicShellBinding />
          {isTablet && miniShown ? <MusicDock left={insets.left} /> : null}
          {octaveOverlays.map(({ component: Overlay, requires }, i) => (
            <OctaveRequires key={i} requires={requires}>
              <Overlay />
            </OctaveRequires>
          ))}
        </View>,
      )}
    </OctaveChromeContext.Provider>
  );
}

const styles = StyleSheet.create({
  root: { flex: 1 },
  pages: { flex: 1, overflow: "hidden" },
});
