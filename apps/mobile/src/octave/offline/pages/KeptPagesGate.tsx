/**
 * Octave (mobile) — les pages gardées (`keptPages.ts`) reviennent AVANT le premier rendu d'Octave. Au lancement dans Octave, leur
 * lecture est partie tout de suite (`octaveLaunch.ts`) : finie, elles se posent dans ce tour, et la page se peint d'un coup. Sinon
 * on attend au plus `PAGES_WAIT_MS`.
 */
import { useEffect, useMemo, useState, type ReactNode } from "react";
import { View } from "react-native";
import { useQueryClient } from "@tanstack/react-query";
import { markBoot } from "@/bootIntro/bootTimeline";
import { useTheme } from "@/theme";
import { currentOctaveOwner } from "../../cache/octavePageStore";
import { openKeptPages, showKeptPages } from "./keptPages";

const PAGES_WAIT_MS = 200;

export function KeptPagesGate({ children }: { children: ReactNode }) {
  const client = useQueryClient();
  const { colors } = useTheme();
  const owner = useMemo(currentOctaveOwner, []);
  const [ready, setReady] = useState(() => owner === null || showKeptPages(client, owner));

  useEffect(() => {
    if (owner === null) return;
    let alive = true;
    const wait = setTimeout(() => setReady(true), PAGES_WAIT_MS);
    void openKeptPages(owner).then(() => {
      if (!alive) return;
      showKeptPages(client, owner);
      markBoot("octaveCache");
      setReady(true);
    });
    return () => {
      alive = false;
      clearTimeout(wait);
    };
  }, [client, owner]);

  return ready ? <>{children}</> : <View style={{ flex: 1, backgroundColor: colors.surface.s0 }} />;
}
