import { useState } from "react";
import { findNodeHandle, type View } from "react-native";
import { EMPTY_FOCUS_TRACK, isPassingFocus, trackFocus, type FocusTrack } from "@tentacle-tv/tv-core";
import type { FocusBinder, FocusBinding } from "../../../redesign/focus/focusBinding";
import { claimTvFocus } from "../../../hooks/useTvFocusClaim";
import { PLATFORM_TRAITS } from "../../traits";
import { SECTION_NEIGHBORS } from "./sectionNeighbors";
import { DISABLED_TARGET, targetEffects } from "./targetEffects";

/**
 * Le magasin de focus d'un écran refondu — la moitié « app » du port du focus
 * (`redesign/focus/focusBinding.tsx`).
 *
 * Les vues de la refonte ne connaissent que leurs clés (`hero:primary`,
 * `nav:Home`, `resume:3`…). Le magasin répond, clé par clé, par une liaison
 * STABLE : la référence du nœud natif et l'observation du focus. Il sait donc
 * à tout instant quel nœud porte quelle clé, laquelle a le focus et laquelle
 * l'avait en dernier — de quoi poser l'entrée d'un écran, rendre le focus au
 * retour, viser un guide ou une destination, sans qu'une vue le sache.
 *
 * Un magasin par écran (`useFocusStore`) : la pile garde plusieurs écrans
 * montés, et leurs clés se ressemblent. Le suivi des clés (la courante, la
 * dernière) est la règle de tv-core (`focus/focusTrack.ts`) ; le magasin tient
 * les nœuds natifs et applique les réclamations.
 *
 * Il traduit aussi la FORME qu'une cible déclare (`FocusTarget form`) en
 * effets natifs du focus — la parallaxe au pouce sur Apple TV
 * (`targetEffects.ts`) —, et
 * celle d'un groupe (`FocusSection`) en règle de voisinage
 * (`sectionNeighbors.ts`) : figées avec la liaison.
 */

/**
 * `passing` : une prise DE PASSAGE (tv-core `isPassingFocus`) — Android la
 * donne un instant au premier focalisable pendant qu'un élément déjà annoncé
 * s'attache ; jamais sur tvOS (trait `passingFocus`). Ce qui s'ouvre au focus (la navigation) ne
 * s'ouvre pas pour elle.
 */
export type FocusListener = (focusKey: string, focused: boolean, passing: boolean) => void;
export type NodeListener = (focusKey: string, node: View | null) => void;

/** Ce que l'intégration peut ajouter à une clé : props natives, garde anti-clic
 *  fantôme, conteneur d'un groupe (`FocusGroup`). */
export type FocusExtras = Pick<FocusBinding, "native" | "phantomPressGuard" | "container">;

export interface FocusStore {
  /** Le `bind` du port — stable pour la vie du magasin. */
  readonly binder: FocusBinder;
  /** Le nœud natif monté sous cette clé, ou null. */
  node(focusKey: string): View | null;
  /** Son numéro natif (`findNodeHandle`) : `nextFocus*`, destinations d'un guide. */
  handle(focusKey: string): number | null;
  /**
   * Ajoute des props natives, la garde ou un conteneur à une clé (`null` :
   * les retire).
   * Lu au RENDU de la cible : à poser avant qu'elle se monte. Pour agir sur une
   * cible déjà montée, `claim` — ou `setNativeProps` sur `node(key)`.
   */
  bind(focusKey: string, extras: FocusExtras | null): void;
  /**
   * Réclame le focus pour la clé ; rend l'annulation. Une cible pas encore
   * montée est visée dès son montage. Le nœud est relu à chaque étape, jamais
   * capturé : une cible démontée en route ne reçoit rien. `at` : la clé à viser,
   * relue elle aussi — un titre que sa liste déplace pendant les écritures
   * (tv-core `focus/titleFollow`, `aim`).
   */
  claim(focusKey: string, at?: () => string): () => void;
  /**
   * Pose le focus natif sur la clé TOUT DE SUITE (`requestTVFocus` : la
   * commande part avant ce que le même geste fera ensuite, une navigation par
   * exemple). Faux si la cible n'est pas montée. Hors d'une `Modal` seulement.
   */
  focusNow(focusKey: string): boolean;
  /** La clé qui porte le focus natif, ou null. */
  focusedKey(): string | null;
  /** La dernière clé focalisée — elle reste après la perte du focus. */
  lastFocusedKey(): string | null;
  /** Prise et perte du focus, clé par clé. Rend le désabonnement. */
  subscribe(listener: FocusListener): () => void;
  /** Montage et démontage des nœuds, clé par clé (un guide qui vise une
   *  cible se redessine quand elle arrive). Rend le désabonnement. */
  subscribeNodes(listener: NodeListener): () => void;
}

type Settable = { setNativeProps?: (props: object) => void };
type Requestable = { requestTVFocus?: () => void };

export function createFocusStore(): FocusStore {
  const nodes = new Map<string, View>();
  const extras = new Map<string, FocusExtras>();
  const bindings = new Map<string, FocusBinding>();
  const listeners = new Set<FocusListener>();
  const nodeListeners = new Set<NodeListener>();
  /** Réclamations en attente du montage de leur cible. */
  const pending = new Map<string, Set<() => void>>();
  let track: FocusTrack = EMPTY_FOCUS_TRACK;

  const attach = (key: string, node: View | null) => {
    if (node) nodes.set(key, node);
    else nodes.delete(key);
    for (const listener of [...nodeListeners]) listener(key, node);
    const waiting = node ? pending.get(key) : undefined;
    if (waiting) {
      pending.delete(key);
      for (const run of waiting) run();
    }
  };

  const changed = (key: string, focused: boolean) => {
    // Android seulement (trait) : sur tvOS, une clé tenue au moment d'une
    // prise ne dit rien d'un passage (relevé au banc : la règle y changeait
    // la navigation du rail).
    const passing = PLATFORM_TRAITS.passingFocus && focused && isPassingFocus(track, key, (held) => nodes.has(held));
    track = trackFocus(track, key, focused);
    for (const listener of [...listeners]) listener(key, focused, passing);
  };

  const binder: FocusBinder = (key, form) => {
    let binding = bindings.get(key);
    if (!binding) {
      const extra = extras.get(key);
      // Les effets natifs de la forme (la parallaxe au pouce, la règle des
      // sections) d'abord : les props d'une clé (verrous, guides, entrée) les
      // complètent.
      const effects = form === "section" ? SECTION_NEIGHBORS : targetEffects(form);
      binding = {
        ...extra,
        native: effects || extra?.native ? { ...effects, ...extra?.native } : undefined,
        disabledNative: form === "section" ? undefined : (DISABLED_TARGET as Record<string, unknown> | undefined),
        ref: (node: View | null) => attach(key, node),
        onFocus: () => changed(key, true),
        onBlur: () => changed(key, false),
      };
      bindings.set(key, binding);
    }
    return binding;
  };

  const claim = (key: string, at: () => string = () => key): (() => void) => {
    // Le nœud relu à chaque écriture : `claimTvFocus` étale les siennes sur
    // une centaine de millisecondes, pendant lesquelles la cible peut partir.
    const live: Settable = { setNativeProps: (props) => (nodes.get(at()) as Settable | undefined)?.setNativeProps?.(props) };
    if (nodes.has(key)) return claimTvFocus(live);
    let cancelNative: (() => void) | null = null;
    let cancelled = false;
    const run = () => {
      if (!cancelled) cancelNative = claimTvFocus(live);
    };
    const waiting = pending.get(key) ?? new Set();
    waiting.add(run);
    pending.set(key, waiting);
    return () => {
      cancelled = true;
      pending.get(key)?.delete(run);
      cancelNative?.();
    };
  };

  return {
    binder,
    node: (key) => nodes.get(key) ?? null,
    handle: (key) => {
      const node = nodes.get(key);
      return node ? findNodeHandle(node) : null;
    },
    bind: (key, value) => {
      if (value) extras.set(key, value);
      else extras.delete(key);
      bindings.delete(key); // la prochaine lecture reconstruit la liaison
    },
    claim,
    focusNow: (key) => {
      const node = nodes.get(key) as Requestable | undefined;
      if (!node?.requestTVFocus) return false;
      node.requestTVFocus();
      return true;
    },
    focusedKey: () => track.current,
    lastFocusedKey: () => track.last,
    subscribe: (listener) => {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },
    subscribeNodes: (listener) => {
      nodeListeners.add(listener);
      return () => {
        nodeListeners.delete(listener);
      };
    },
  };
}

/** Le magasin d'un écran, créé une fois pour sa vie. */
export function useFocusStore(): FocusStore {
  const [store] = useState(createFocusStore);
  return store;
}
