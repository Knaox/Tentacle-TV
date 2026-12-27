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
import { markBoot } from "@/bootIntro/bootTimeline";
import { useKitSize } from "@/kit";
import { rememberOctavePath } from "../cache/octavePageStore";
import { markOctaveReached } from "../launch/octaveLaunch";
import { octaveOverlays, octaveProviders } from "../registry/octaveRegistry";
import { OctaveRequires } from "../registry/OctaveRequires";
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
  const { pad } = useKitSize();
  const insets = useShellInsets();
  const miniShown = useShell((s) => s.miniShown);
  usePageMemory();
  useOctaveAndroidBack();
  useEffect(() => {
    markOctaveReached();
    markBoot("octaveShell");
  }, []);

  // Sur tablette, la musique a son pied sous les pages (hors d'Octave, elle est dans la colonne).
  const docked = pad && miniShown;
  const chrome = useMemo<OctaveChrome>(() => ({ columnWidth: insets.left, bottomInset: insets.bottom + (docked ? DOCK.height : 0) }), [docked, insets.left, insets.bottom]);

  return (
    <OctaveChromeContext.Provider value={chrome}>
      {withProviders(
        <View style={styles.root}>
          {/* Les pages passent sous la colonne : leurs marges, posées par la coquille, l'évitent. */}
          {children}
          <MusicShellBinding />
          {docked ? <MusicDock left={insets.left} /> : null}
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
});
