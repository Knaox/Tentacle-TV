/**
 * Les FONCTIONS du cœur — pour chacune : disponible ICI ou non, et par quel
 * fournisseur (Jellyfin en direct, serveur Tentacle, le cœur seul). C'est
 * l'ÉTAT que tient le cœur (`capabilities/features`), relu à chaque
 * changement de session et annoncé par `capabilities/changed` : ce que le mode
 * en cours ne sait pas faire n'apparaît pas — ni bouton, ni erreur.
 *
 * Les clés sont celles des FONCTIONS (`domaine.fonction`, `capabilities/
 * features.rs`), pas les clés de capacité du serveur : celles-ci restent
 * lues par `useServerCapability` tant que leurs écrans ne sont pas rebranchés.
 *
 * - cœur en démarrage : rien n'est établi (`settled` faux) — ne rien afficher ;
 * - pas de cœur (client LG, bureau, binaire d'avant) : aucune fonction du cœur,
 *   et c'est un fait (`settled` vrai) : l'appelant garde son chemin d'avant.
 */
import { useSyncExternalStore, type ReactNode } from "react";
import type { FeatureState } from "@tentacle-tv/core/generated/FeatureState";
import type { FeaturesView } from "@tentacle-tv/core/generated/FeaturesView";
import { askCore } from "./askCore";
import type { CoreFeatureKey } from "./coreFeatureKeys";
import { getCoreDoorState, onCoreDoorReady, subscribeCoreDoor } from "./coreDoorStore";

export interface CoreFeatures {
  /** L'absence d'une fonction est un fait (le serveur a répondu, ou il n'y en a pas). */
  settled: boolean;
  byKey: ReadonlyMap<string, FeatureState>;
}

const NOTHING: ReadonlyMap<string, FeatureState> = new Map();
const PENDING: CoreFeatures = { settled: false, byKey: NOTHING };
const NO_CORE: CoreFeatures = { settled: true, byKey: NOTHING };

let fromCore: CoreFeatures | null = null;
let announced = false;
const listeners = new Set<() => void>();

function publish(next: FeaturesView): void {
  fromCore = { settled: next.settled, byKey: new Map(next.features.map((feature) => [feature.key, feature])) };
  for (const listener of [...listeners]) listener();
}

onCoreDoorReady((door) => {
  fromCore = null;
  announced = false;
  door.subscribe((event) => {
    if (event.domain !== "capabilities" || event.type !== "changed") return;
    announced = true;
    publish(event);
  });
  void askCore(door, { domain: "capabilities", type: "features" }).then((answer) => {
    // Une annonce arrivée entre-temps est plus récente que cette réponse.
    if (answer.ok && !announced) publish(answer.data);
  });
});

export function getCoreFeatures(): CoreFeatures {
  const { status } = getCoreDoorState();
  if (status === "absent" || status === "failed") return NO_CORE;
  return fromCore ?? PENDING;
}

/** S'abonne aux changements de l'état des fonctions ; rend de quoi se désabonner. */
export function subscribeCoreFeatures(listener: () => void): () => void {
  listeners.add(listener);
  const offDoor = subscribeCoreDoor(listener);
  return () => {
    listeners.delete(listener);
    offDoor();
  };
}

/** L'état des fonctions du cœur, suivi par React. */
export function useCoreFeatures(): CoreFeatures {
  return useSyncExternalStore(subscribeCoreFeatures, getCoreFeatures, getCoreFeatures);
}

/** Le cœur sait-il rendre `key` ici ? `false` tant que ce n'est pas établi. */
export function useCoreFeature(key: CoreFeatureKey): boolean {
  const read = (): boolean => getCoreFeatures().byKey.get(key)?.available === true;
  return useSyncExternalStore(subscribeCoreFeatures, read, read);
}

/** Ce que le mode en cours ne sait pas faire n'apparaît pas : ni bouton, ni erreur, ni place vide. */
export function CoreFeature({ is, children }: { is: CoreFeatureKey; children: ReactNode }): ReactNode {
  return useCoreFeature(is) ? children : null;
}
