/**
 * Octave (mobile) — le mode musique : sa porte (capacités du serveur), son
 * cache gardé, sa coquille, et la pile de ses pages. Les racines des onglets
 * s'enchaînent en fondu ; une page (album, artiste, playlist…) s'empile, depuis sa pochette.
 * Adresses : `@tentacle-tv/shared/octave/mode` (`octavePaths`), les mêmes que le bureau.
 */

import { useMemo } from "react";
import { withScreenBoundary } from "@/components/problems/ScreenErrorBoundary";
import { MotionStack } from "@/kit/navigation/MotionStack";
import { octaveMotion } from "@/kit/navigation/routeMotion";
import { KeptPagesGate } from "@/octave/offline/pages/KeptPagesGate";
import { OctaveGate } from "@/octave/shell/OctaveGate";
import { OctaveShell } from "@/octave/shell/OctaveShell";
import { OctaveThemeScope } from "@/octave/theme/OctaveThemeScope";
import { useTheme } from "@/theme";

const PAGES = Object.entries(octaveMotion);

export default function OctaveLayout() {
  // L'apparence d'Octave (clair, sombre, verre) avant tout : le fond de la pile la suit aussi.
  return (
    <OctaveThemeScope>
      <OctaveStack />
    </OctaveThemeScope>
  );
}

function OctaveStack() {
  const surface = useTheme().colors.surface.s0;
  const screenOptions = useMemo(() => ({ contentStyle: { backgroundColor: surface } }), [surface]);
  return (
    // Le cache d'abord : sa restauration synchrone (lancement en Octave) se fait avant qu'aucun
    // observateur ne soit monté — jamais un état mis à jour pendant le rendu d'un autre composant —,
    // et la porte lit aussitôt le statut gardé.
    <KeptPagesGate>
      <OctaveGate>
        <OctaveShell>
          <MotionStack screenOptions={screenOptions} screenLayout={withScreenBoundary}>
            {PAGES.map(([name, options]) => <MotionStack.Screen key={name} name={name} options={options} />)}
          </MotionStack>
        </OctaveShell>
      </OctaveGate>
    </KeptPagesGate>
  );
}
