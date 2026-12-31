import { useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import { OFFLINE_VEIL, OFFLINE_VEIL_FOCUS, OFFLINE_VEIL_KEYS } from "@tentacle-tv/tv-core";
import { connectivityCaseOf } from "@tentacle-tv/shared";
import { useTentacleConfig } from "@tentacle-tv/api-client";
import { directMarkOf } from "../../core/directSession";
import { useServerReachability } from "../../hooks/serverReachability";
import { FocusBindingProvider } from "../../redesign/focus/focusBinding";
import { OfflineOverlay } from "../../redesign/screens/overlays/OfflineOverlay";
import { useUnpairDevice } from "../../hooks/useUnpairDevice";
import { useFocusStore } from "../../platform/tvos/focus/focusStore";
import { TrapFocusGuide } from "../../platform/tvos/focus/focusGuides";
import { useKeepFocusWithin } from "../../platform/tvos/focus/useKeepFocusWithin";
import { useExitOnBack } from "../../platform/backScope";

/**
 * Le voile hors ligne de la refonte (Apple TV), monté par `OfflineBanner`
 * quand `useServerReachable` tombe.
 *
 * Le focus reste DANS le panneau (piège du groupe `offline:panel`, et
 * reprise de ce qu'un écran d'en dessous réclamerait). Menu n'y est jamais
 * intercepté : monté hors des écrans, le panneau n'est sur le chemin d'aucun,
 * l'appui remonte jusqu'à l'application et renvoie à l'accueil de tvOS —
 * la règle qu'App Review vérifie ; sur Android TV, Retour y quitte de même
 * (`useExitOnBack`), au lieu d'agir sur l'écran caché. Ces décisions sont celles de tv-core
 * (`panels/overlayFocus`) ; ce câblage les applique.
 *
 * « Déjumeler cet appareil » (double appui, tenu par la vue) est le
 * déjumelage commun (`unpairDevice`, origine `offline`) : rien n'y attend
 * le réseau, il passe même pendant une lecture, et la révocation part quand
 * le serveur revient.
 */
export function OfflineRedesign({ visible, onRetry }: {
  visible: boolean;
  onRetry: () => void | Promise<unknown>;
}) {
  return visible ? <OfflineSurface onRetry={onRetry} /> : null;
}

function OfflineSurface({ onRetry }: { onRetry: () => void | Promise<unknown> }) {
  const unpairDevice = useUnpairDevice();
  const unpair = useCallback(() => unpairDevice("offline"), [unpairDevice]);
  // Le cas dit par la sonde : pas de réseau, ou le serveur (shared `connectivityCase.ts`).
  const { reason } = useServerReachability();
  const { storage } = useTentacleConfig();
  const jellyfinAlone = directMarkOf(storage) !== null;
  const [retrying, setRetrying] = useState(false);

  const store = useFocusStore();
  // Le piège naît avec le panneau : un groupe se lie dès son premier rendu.
  useState(() => store.bind(OFFLINE_VEIL.group, OFFLINE_VEIL_FOCUS.trapped ? { container: TrapFocusGuide } : null));
  useKeepFocusWithin(store, OFFLINE_VEIL_KEYS, OFFLINE_VEIL_FOCUS.entry);
  useExitOnBack(true);

  const retry = useCallback(() => {
    setRetrying(true);
    void Promise.resolve(onRetry()).finally(() => setRetrying(false));
  }, [onRetry]);

  return (
    <View pointerEvents="box-none" style={styles.cover}>
      <FocusBindingProvider bind={store.binder}>
        <OfflineOverlay
          cause={connectivityCaseOf(reason) ?? "server"}
          jellyfinAlone={jellyfinAlone}
          retrying={retrying}
          onRetry={retry}
          onUnpair={unpair}
        />
      </FocusBindingProvider>
    </View>
  );
}

const styles = StyleSheet.create({
  // Par-dessus TOUT ce que l'app monte à côté des écrans : le rail actuel
  // (`zIndex` 100) comme les bandeaux montés après lui.
  cover: { ...StyleSheet.absoluteFillObject, zIndex: 999 },
});
