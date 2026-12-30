import { useCallback, useEffect, useMemo, useRef, useState, type Component, type Ref } from "react";
import type { View } from "react-native";
import type { PlayerOverlay } from "@tentacle-tv/shared";
import {
  PLAYER_BAR_KEY, PLAYER_OSD_KEYS, playerFocusClaims, preferredFocusOf, rememberRowKey, skipIslandGuides, skipPillFocus,
  STILL_WATCHING_TV_KEYS,
} from "@tentacle-tv/tv-core";
import type { FocusBinder, FocusBinding } from "../../redesign/focus/focusBinding";
import { noteBarFocus, setSkipNode } from "../../components/player/focus/osdFocusBus";
import { useOverlayFocus, type TransportKey } from "../../components/player/focus/useOverlayFocus";
import { useSkipPillFocus } from "../../components/player/focus/useSkipPillFocus";
import { PLAYER_GROUP_CONTAINERS, withExitLock, withPreferredFocus, type PlayerFocusState } from "../../platform/player";
import type { FocusStore } from "../../platform/tvos/focus/focusStore";
import { useEndExitLocked } from "./endExitLock";
import { usePanelReturnFocus } from "./usePanelReturnFocus";

/**
 * Le focus du lecteur Apple TV, posé sur l'habillage refondu par le port
 * (`FocusBindingProvider`). Rien n'y est réinventé : ce sont les mécanismes
 * de l'habillage actuel, branchés sur des clés au lieu de refs.
 * - L'habillage : la mémoire PARTAGÉE du dernier bouton (`useOverlayFocus`,
 *   restauration au signal, cycle de préférence propre à tvOS), et la garde
 *   anti-clic fantôme sur chacun de ses boutons. La BARRE en fait partie :
 *   tant qu'elle a le focus, le bus le dit aux contrôles (←/→ y défilent), et
 *   le pont dessous rend la dernière commande visitée (`readRowKey`).
 * - La pilule de saut : `useSkipPillFocus` (réclamation au front montant,
 *   relais quand elle s'en va), son nœud publié sur le bus, sa préférence
 *   d'origine (« Masquer » quand ça part tout seul).
 * - Les entrées : l'écran de chargement (Retour, ou Réessayer), la carte
 *   « À suivre », l'affiche de fin, la feuille (Pistes, Réglages) et « Vous
 *   regardez encore ? » (« Continuer », puis « Reprendre ») RÉCLAMENT le focus
 *   à leur apparition — `hasTVPreferredFocus` seul n'est honoré qu'au montage,
 *   et ignoré quand le moteur tient déjà un élément ailleurs. « Retour à la
 *   fiche », à la fin d'un épisode, reste infocalisable tant que « Lire
 *   maintenant » n'a pas eu le focus (`useEndExitLocked`).
 * Le reste des clés passe par le magasin de l'écran (nœud, focus, réclamation).
 * Qui prend le focus, quelle préférence, quelle sortie reste verrouillée : les
 * règles de tv-core (`player/playerFocus.ts`) ; leur application native :
 * `platform/tvos/player`.
 */

const OSD_KEYS: Readonly<Record<string, TransportKey>> = PLAYER_OSD_KEYS;
/** Les boutons de « Vous regardez encore ? ». */
const STILL_WATCHING_KEYS: ReadonlySet<string> = new Set(Object.values(STILL_WATCHING_TV_KEYS));

export interface PlayerFocusArgs {
  store: FocusStore;
  /** Signal et cible de la restauration de l'habillage (`useTVPanelControls`). */
  osdFocusSignal: number;
  osdFocusTargetRef: { readonly current: TransportKey | undefined };
  scrubbing: boolean;
  overlay: PlayerOverlay;
  /** La pilule est À L'ÉCRAN (même règle que `PlayerChromeView`). */
  pillShown: boolean;
  /** L'habillage est affiché (`controls.overlayVisible`). */
  overlayVisible: boolean;
  showSettings: boolean;
  showEpisodes: boolean;
  /** L'écran de chargement couvre la dalle ; `failed` : l'ouverture a échoué. */
  loading: boolean;
  failed: boolean;
  upNextShown: boolean;
  endShown: boolean;
  /** L'option de la feuille (Pistes, Réglages) qui prend le focus à l'ouverture, ou null (fermée). */
  sheetEntryKey: string | null;
  /** La pilule qui a ouvert la feuille (`player:tracks`, `player:settings`) : le focus y revient. */
  sheetOpener: string;
  activeSeasonIndex: number;
  /** « Vous regardez encore ? » : le bouton qui prend le focus (« Continuer », puis « Reprendre »), ou null. */
  stillWatchingEntry: string | null;
}

/** Les groupes ne portent qu'un conteneur, identique d'un rendu à l'autre. */
const GROUP_BINDINGS: Readonly<Record<string, FocusBinding>> = Object.fromEntries(
  Object.entries(PLAYER_GROUP_CONTAINERS).map(([key, container]) => [key, { container }]),
);

function applyRef(ref: Ref<View> | undefined, node: View | null) {
  if (typeof ref === "function") ref(node);
}

/** Réclame le focus pour `key` quand `active` DEVIENT vrai (ou que la clé change). */
function useClaimOnRise(store: FocusStore, key: string | null, active: boolean) {
  useEffect(() => {
    if (!active || !key) return;
    return store.claim(key);
  }, [store, key, active]);
}

export function usePlayerFocus(args: PlayerFocusArgs): { binder: FocusBinder; state: PlayerFocusState; onPanelExited: () => void } {
  const { store, overlay, pillShown, showSettings, showEpisodes } = args;

  const osd = useOverlayFocus({
    focusSignal: args.osdFocusSignal,
    scrubbing: args.scrubbing,
    focusTargetRef: args.osdFocusTargetRef,
  });

  // La pilule : ses deux boutons, lus dans le magasin au moment où il le faut.
  const skipRef = useMemo(() => ({ get current() { return store.node("player:skip"); } }), [store]);
  const dismissRef = useMemo(() => ({ get current() { return store.node("player:skip-dismiss"); } }), [store]);
  // Ce qui revient par l'habillage a déjà été refusé : il se montre, il ne
  // s'impose pas.
  const { refusable, grabs } = skipPillFocus({ overlay, pillShown, showSettings });
  const pill = useSkipPillFocus({
    skipRef, dismissRef, shown: pillShown, grabs, refusable, overlayVisible: args.overlayVisible,
    focusOwnedElsewhere: overlay.kind === "nextCard" || showSettings || showEpisodes,
  });

  // Miroirs lus par les liaisons STABLES : elles ne se recréent jamais.
  const osdRef = useRef(osd);
  osdRef.current = osd;
  const pillRef = useRef(pill);
  pillRef.current = pill;
  const [stable] = useState(() => new Map<string, FocusBinding>());

  const stableBinding = useCallback((key: string): FocusBinding => {
    const cached = stable.get(key);
    if (cached) return cached;
    // Le magasin répond toujours ; le type du port admet « rien ».
    const base: FocusBinding = store.binder(key) ?? {};
    const transport = OSD_KEYS[key];
    let binding: FocusBinding = base;
    if (transport) {
      binding = {
        ...base,
        ref: (node: View | null) => { applyRef(base.ref, node); osdRef.current.registerButton(transport)(node); },
        onFocus: () => {
          base.onFocus?.();
          osdRef.current.buttonProps(transport).onFocus();
          if (key === PLAYER_BAR_KEY) noteBarFocus(true);
        },
        onBlur: () => { base.onBlur?.(); if (key === PLAYER_BAR_KEY) noteBarFocus(false); },
        phantomPressGuard: true,
      };
    } else if (STILL_WATCHING_KEYS.has(key)) {
      // L'encart paraît sans un geste, et « Reprendre » naît sous l'OK qui vient de
      // presser « Mettre en pause » : seul un appui COMMENCÉ sur le bouton compte.
      binding = { ...base, phantomPressGuard: true };
    } else if (key === "player:skip" || key === "player:skip-dismiss") {
      const which = key === "player:skip" ? "skip" : "dismiss";
      binding = {
        ...base,
        ref: (node: View | null) => {
          applyRef(base.ref, node);
          // Android TV : HAUT depuis la rangée vise ce nœud (bus de l'habillage).
          if (which === "skip") setSkipNode((node as unknown as Component | null) ?? null);
        },
        onFocus: () => { base.onFocus?.(); pillRef.current.handlers[which].onFocus(); },
        onBlur: () => { base.onBlur?.(); pillRef.current.handlers[which].onBlur(); },
      };
    }
    stable.set(key, binding);
    return binding;
  }, [store, stable]);

  const { failed, sheetEntryKey } = args;
  const endExitLocked = useEndExitLocked(store, args.endShown);
  const binder = useCallback<FocusBinder>((key) => {
    const group = GROUP_BINDINGS[key];
    if (group) return group;
    const binding = stableBinding(key);
    if (key === "end:leave" && endExitLocked) return withExitLock(binding);
    return withPreferredFocus(binding, preferredFocusOf(key, { grabs, refusable, failed, sheetEntryKey }));
  }, [stableBinding, grabs, refusable, failed, sheetEntryKey, endExitLocked]);

  // Cinq réclamations, toujours dans le même ordre (règle des crochets).
  const [loadingClaim, upNextClaim, endClaim, sheetClaim, stillWatchingClaim] = playerFocusClaims({
    loading: args.loading, failed, upNextShown: args.upNextShown, endShown: args.endShown, sheetEntryKey,
    stillWatchingEntry: args.stillWatchingEntry,
  });
  useClaimOnRise(store, loadingClaim.key, loadingClaim.active);
  useClaimOnRise(store, upNextClaim.key, upNextClaim.active);
  useClaimOnRise(store, endClaim.key, endClaim.active);
  useClaimOnRise(store, sheetClaim.key, sheetClaim.active);
  useClaimOnRise(store, stillWatchingClaim.key, stillWatchingClaim.active);
  // Un panneau refermé rend le focus à son bouton, à la fin de son fondu.
  const onPanelExited = usePanelReturnFocus(store, showSettings, showEpisodes, args.sheetOpener, args.overlayVisible);

  // La dernière commande visitée de la rangée : ce que rend BAS depuis la barre.
  const rowKey = useRef<string | null>(null);
  useEffect(() => store.subscribe((key, focused) => {
    if (focused) rowKey.current = rememberRowKey(rowKey.current, key);
  }), [store]);
  // Le lecteur parti, la barre n'a plus le focus.
  useEffect(() => () => noteBarFocus(false), []);
  const [readRowKey] = useState(() => () => rowKey.current);

  const state = useMemo<PlayerFocusState>(() => {
    const island = skipIslandGuides({ refusable, overlayVisible: args.overlayVisible, islandFocused: pill.islandFocused });
    return { store, islandTrap: island.trap, islandExit: island.exits, activeSeasonIndex: args.activeSeasonIndex, readRowKey };
  }, [store, refusable, args.overlayVisible, pill.islandFocused, args.activeSeasonIndex, readRowKey]);

  return { binder, state, onPanelExited };
}
