import { useCallback, useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useCoreDoorState } from "@tentacle-tv/api-client";
import { ENGINE_DOWN, OFFLINE_VEIL_FOCUS } from "@tentacle-tv/tv-core";
import { isEngineLaunched, restartEngine } from "../../core/coreBoot";
import { useExitOnBack } from "../../platform/backScope";
import { TrapFocusGuide } from "../../platform/tvos/focus/focusGuides";
import { useFocusStore } from "../../platform/tvos/focus/focusStore";
import { useKeepFocusWithin } from "../../platform/tvos/focus/useKeepFocusWithin";
import { FocusBindingProvider } from "../../redesign/focus/focusBinding";
import { EngineDownOverlay } from "../../redesign/screens/overlays/EngineDownOverlay";

/**
 * Un écran de l'app a-t-il BESOIN du moteur ? Tant que non (vague 1 : ils gardent tous leur chemin d'avant), un moteur qui ne
 * démarre pas n'enlève rien à personne : couvrir l'app serait pire que la panne. À passer à vrai avec le premier écran qui
 * n'a plus d'autre chemin que lui.
 */
const SCREENS_NEED_ENGINE = false;

/** Un premier essai qui répond aussitôt « non » ne ferait pas cligner le bouton. */
const RETRY_SHOWN_MS = 600;

/**
 * LE MOTEUR N'A PAS DÉMARRÉ : l'app le dit au lieu de montrer des pages vides. Même tenue que le voile hors ligne : le focus
 * reste dans la page, Menu et Retour quittent l'app. « Réessayer » relance le moteur, et lui seul ; s'il finit par démarrer,
 * la page s'en va et les écrans, montés dessous, reçoivent leurs réponses.
 */
export function EngineDownRedesign({ needed = SCREENS_NEED_ENGINE }: { needed?: boolean }) {
  const { status, failure } = useCoreDoorState();
  const down = status === "failed" || (status === "absent" && isEngineLaunched());
  // Pendant un nouvel essai la porte redevient « en démarrage » : la page reste, sans cligner.
  const [cause, setCause] = useState<string | null>(null);
  useEffect(() => {
    if (down) setCause(failure ?? "absent");
    else if (status === "ready") setCause(null);
  }, [down, failure, status]);
  return needed && cause !== null ? <EngineDownSurface cause={cause} /> : null;
}

function EngineDownSurface({ cause }: { cause: string }) {
  const [retrying, setRetrying] = useState(false);
  const store = useFocusStore();
  useState(() => store.bind(ENGINE_DOWN.group, OFFLINE_VEIL_FOCUS.trapped ? { container: TrapFocusGuide } : null));
  useKeepFocusWithin(store, ENGINE_DOWN_KEYS, ENGINE_DOWN.retry);
  useExitOnBack(true);
  const retry = useCallback(() => {
    setRetrying(true);
    const shown = new Promise((resolve) => setTimeout(resolve, RETRY_SHOWN_MS));
    void Promise.all([restartEngine(), shown]).finally(() => setRetrying(false));
  }, []);
  return (
    <View pointerEvents="box-none" style={styles.cover}>
      <FocusBindingProvider bind={store.binder}>
        <EngineDownOverlay cause={cause} retrying={retrying} onRetry={retry} />
      </FocusBindingProvider>
    </View>
  );
}

const ENGINE_DOWN_KEYS: readonly string[] = [ENGINE_DOWN.retry];

const styles = StyleSheet.create({
  // Au-dessus du voile hors ligne : sans moteur, il n'y a rien à réessayer dessous.
  cover: { ...StyleSheet.absoluteFillObject, zIndex: 1100 },
});
