/**
 * Octave (mobile) — la portée de la musique gardée, montée UNE fois autour de la
 * coquille d'Octave (registre de m1, `providers`) : la porte calculée une fois
 * (`useMusicOfflineSurface`), la tenue à jour des playlists et des titres likés
 * gardés (réglage d'appareil, allumé par défaut), les identités changées. Chaque
 * bouton, marque et rangée la lit (`useOfflineSurface`) sans requête de plus.
 */

import { useEffect, useMemo, type ReactNode } from "react";
import { MusicOfflineContext, publishMusicOffline } from "./musicOfflineContext";
import { useKeptAutoSync } from "./useKeptAutoSync";
import { useKeptRenames } from "./useKeptRenames";
import { useMusicOfflineProvider } from "./useMusicOfflineProvider";
import { useMusicOfflineSurface } from "./useMusicOfflineSurface";
import { octaveAutoSync } from "../settings/octaveSettings";
import { useOctaveOrderSync } from "./orderSync/useOctaveOrderSync";

export function MusicOfflineScope({ children }: { children: ReactNode }) {
  const provider = useMusicOfflineProvider();
  const surface = useMusicOfflineSurface(provider);
  // « Tenir à jour les playlists gardées sur cet appareil » : le réglage d'appareil d'Octave (allumé par défaut).
  useKeptAutoSync(surface, provider, octaveAutoSync.use());
  useKeptRenames(surface, provider);
  // Les ordres changés sans réseau partent au retour ; la copie gardée des ordres suit ce qui change ailleurs.
  useOctaveOrderSync();
  const value = useMemo(() => ({ surface, provider }), [surface, provider]);
  useEffect(() => publishMusicOffline(value), [value]);
  useEffect(() => () => publishMusicOffline(null), []);
  return <MusicOfflineContext.Provider value={value}>{children}</MusicOfflineContext.Provider>;
}
