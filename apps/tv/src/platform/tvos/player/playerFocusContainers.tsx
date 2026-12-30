import { createContext, useCallback, useContext, useEffect, useMemo, useState, useSyncExternalStore, type ComponentType } from "react";
import { StyleSheet, TVFocusGuideView, View, type FocusDestination } from "react-native";
import { barBridgeTarget, PLAYER_SCREEN_ENTRIES } from "@tentacle-tv/tv-core";
import type { FocusGroupContainerProps } from "../../../redesign/focus/focusBinding";
import { osdPlayPauseNodeRef } from "../../../components/player/focus/osdFocusBus";
import { AutoFocusGuide, TrapFocusGuide } from "../focus/focusGuides";
import { guideFocusable } from "../focus/guideFocusable";
import type { FocusStore } from "../focus/focusStore";

/**
 * Les GUIDES de focus du lecteur Apple TV, posés sur les groupes que ses vues
 * nomment (`FocusGroup`). Ce sont ceux de l'habillage actuel, un par un, tous
 * payés par une régression (cf. `TVPlayerOverlay`, `TVPlaybackOverlay`,
 * `TVPlayerEpisodePanel`, `TVSeasonPills`) :
 * - l'habillage MÉMORISE son dernier bouton (`autoFocus`) : c'est là que le
 *   focus revient de la pilule, et là qu'il se pose quand l'habillage revient ;
 * - sous la BARRE, un pont rend la dernière commande visitée : elle court d'un
 *   bord à l'autre, la géométrie en choisirait une au hasard ;
 * - la pilule retient le focus entre « Passer » et « Masquer » pendant un
 *   décompte ; quand l'habillage est là, elle en ressort vers lecture/pause
 *   (BAS) ;
 * - cartes, fin d'épisode et panneaux le retiennent tant qu'ils sont ouverts ;
 *   les écrans qui couvrent la vidéo (ouverture, fin) et le message-outil
 *   activé aussi, leur sortie comprise, sans choisir par où l'on y entre
 *   (`ScreenTrap`) ;
 * - la bande des saisons fait entrer par la saison AFFICHÉE.
 *
 * Chaque conteneur est un composant de MODULE (identité stable, exigée par le
 * port) ; ce qui varie se lit dans `PlayerFocusState`. La mémoire et le piège
 * sont ceux de tous les écrans (`focus/focusGuides`) ; seuls les ponts sont
 * propres au lecteur. Où mènent-ils, qui retient : les règles de tv-core
 * (`player/playerFocus.ts`) ; ici, leur application native.
 */

export interface PlayerFocusState {
  store: FocusStore;
  /** La pilule retient le focus à gauche et à droite (décompte, habillage caché). */
  islandTrap: boolean;
  /** La sortie de la pilule vers lecture/pause : habillage visible, focus dans l'îlot. */
  islandExit: boolean;
  /** Le rang de la saison affichée dans la bande du panneau des épisodes. */
  activeSeasonIndex: number;
  /** La dernière commande visitée de la rangée (tv-core `rememberRowKey`), lue au moment où la barre prend le focus. */
  readRowKey: () => string | null;
}

const PlayerFocusContext = createContext<PlayerFocusState | null>(null);
export const PlayerFocusStateProvider = PlayerFocusContext.Provider;

function usePlayerFocusState(): PlayerFocusState {
  const state = useContext(PlayerFocusContext);
  if (!state) throw new Error("PlayerFocusStateProvider manquant autour de l'habillage du lecteur");
  return state;
}

/**
 * Une destination qui suit un nœud du magasin, relu après CHAQUE rendu : la
 * cible naît après le guide (les saisons arrivent du serveur, une pastille se
 * remonte), et le magasin ne prévient pas d'un montage. L'état ne change que
 * si le nœud a changé — pas de boucle.
 */
function useStoreDestination(store: FocusStore, key: string): FocusDestination[] {
  const [destinations, setDestinations] = useState<FocusDestination[]>([]);
  // eslint-disable-next-line react-hooks/exhaustive-deps -- relu après chaque rendu, voulu (cf. ci-dessus)
  useEffect(() => {
    const node = store.node(key) as FocusDestination | null;
    if (node && destinations[0] !== node) setDestinations([node]);
  });
  return destinations;
}

/**
 * La destination VIVANTE d'un écran : la première de ses clés dont le nœud est
 * monté, relue après chaque rendu et à chaque montage — jamais un nœud parti
 * (« Réessayer » disparaît quand l'ouverture repart).
 */
function useLiveDestination(store: FocusStore, keys: readonly string[]): FocusDestination[] {
  const [destinations, setDestinations] = useState<FocusDestination[]>([]);
  const aim = useCallback(() => {
    const key = keys.find((k) => store.node(k));
    const node = key ? (store.node(key) as FocusDestination | null) : null;
    setDestinations((prev) => (node ? (prev[0] === node ? prev : [node]) : prev.length ? [] : prev));
  }, [store, keys]);
  useEffect(() => store.subscribeNodes((key) => keys.includes(key) && aim()), [store, keys, aim]);
  // Relu après chaque rendu, voulu : la cible peut naître sans que le magasin le dise à temps.
  useEffect(aim);
  return destinations;
}

/**
 * Un PIÈGE D'ÉCRAN : le focus ne quitte pas un écran qui couvre la vidéo — ni
 * par une direction, ni vers l'habillage qu'il cache (infocalisable dessous :
 * mesuré, un saut y laissait l'app sans aucun focus). Sa destination est
 * l'entrée de l'écran, pour un focus qui y ARRIVE d'ailleurs ; pas
 * d'`autoFocus`, qui entrerait par la cible la plus en haut à gauche.
 */
function ScreenTrap({ destinations, style, pointerEvents, children }: FocusGroupContainerProps & { destinations: FocusDestination[] }) {
  return (
    <TVFocusGuideView
      destinations={destinations}
      focusable={guideFocusable(destinations.length > 0)}
      trapFocusUp
      trapFocusDown
      trapFocusLeft
      trapFocusRight
      style={style}
      pointerEvents={pointerEvents}
    >
      {children}
    </TVFocusGuideView>
  );
}

/** L'ouverture : « Réessayer » quand elle a échoué, sinon « Retour » — la seule action. */
function LoadingScreenGroup(props: FocusGroupContainerProps) {
  const { store } = usePlayerFocusState();
  return <ScreenTrap {...props} destinations={useLiveDestination(store, PLAYER_SCREEN_ENTRIES.loading)} />;
}

/** La fin d'un épisode : « Lire maintenant » ; « Retour à la fiche » est à sa droite, la note dessous. */
function EndScreenGroup(props: FocusGroupContainerProps) {
  const { store } = usePlayerFocusState();
  return <ScreenTrap {...props} destinations={useLiveDestination(store, PLAYER_SCREEN_ENTRIES.end)} />;
}

/** Le message-outil : « Réessayer maintenant » ; Retour quitte la lecture. */
function TroubleScreenGroup(props: FocusGroupContainerProps) {
  const { store } = usePlayerFocusState();
  return <ScreenTrap {...props} destinations={useLiveDestination(store, PLAYER_SCREEN_ENTRIES.trouble)} />;
}

/**
 * Un PONT : un guide qui renvoie le focus vers ses destinations — et qui, sans
 * destination, n'est plus rien. Il faut le dire : react-native-tvos marque
 * sélectionnable tout guide dont `destinations` est un tableau, même vide ;
 * le guide retombé en simple vue devient alors FOCALISABLE (mesuré : « haut »
 * depuis les commandes posait le focus sur la frise elle-même, invisible).
 */
export function BridgeGuide({ destinations, style, pointerEvents, children }: FocusGroupContainerProps & { destinations: FocusDestination[] }) {
  return (
    <TVFocusGuideView
      destinations={destinations}
      focusable={guideFocusable(destinations.length > 0)}
      style={style}
      pointerEvents={pointerEvents}
    >
      {children}
    </TVFocusGuideView>
  );
}

/** Armé : un guide ; désarmé : une simple vue, que le moteur de focus ignore —
 *  un guide sans destination garde son `UIFocusGuide` et intercepte encore
 *  (mesuré sur la bande-annonce). */
export function ArmedBridge({ destinations, ...props }: FocusGroupContainerProps & { destinations: FocusDestination[] }) {
  if (destinations.length === 0) return <View style={props.style} pointerEvents={props.pointerEvents}>{props.children}</View>;
  return <BridgeGuide {...props} destinations={destinations} />;
}

/**
 * Le pont SOUS LA BARRE (tv-core `barBridgeTarget`), entre elle et la rangée
 * de commandes : BAS depuis la barre rend la dernière commande visitée,
 * lecture/pause sinon. Il n'existe que tant que la barre a le focus : HAUT
 * depuis une commande le traverse et rejoint la barre.
 */
function BarBridgeGroup(props: FocusGroupContainerProps) {
  const { store, readRowKey } = usePlayerFocusState();
  const subscribe = useCallback((notify: () => void) => store.subscribe(() => notify()), [store]);
  const focusedKey = useSyncExternalStore(subscribe, store.focusedKey, store.focusedKey);
  const target = barBridgeTarget(focusedKey, readRowKey());
  // Une commande partie (l'épisode suivant n'a plus de précédent) : lecture/pause.
  const node = target ? store.node(target) ?? store.node("player:playpause") : null;
  const destinations = useMemo(() => (node ? [node as unknown as FocusDestination] : []), [node]);
  return <ArmedBridge {...props} destinations={destinations} />;
}

/**
 * La pilule de saut et sa SORTIE, montée seulement tant que l'habillage est
 * là et que le focus est DANS l'îlot : posée en permanence, sa zone
 * recouvrirait la barre et happerait la remontée depuis les commandes. BAS
 * mène à lecture/pause.
 */
function IslandGroup({ style, pointerEvents, children }: FocusGroupContainerProps) {
  const { islandTrap, islandExit } = usePlayerFocusState();
  const playPause = islandExit ? osdPlayPauseNodeRef.current : null;
  const exit = useMemo(() => (playPause ? [playPause] : null), [playPause]);
  return (
    <View pointerEvents="box-none">
      <TVFocusGuideView autoFocus trapFocusLeft={islandTrap} trapFocusRight={islandTrap} style={style} pointerEvents={pointerEvents}>
        {children}
      </TVFocusGuideView>
      {exit ? <TVFocusGuideView destinations={exit} style={styles.islandExit} /> : null}
    </View>
  );
}

function SeasonsGroup(props: FocusGroupContainerProps) {
  const { store, activeSeasonIndex } = usePlayerFocusState();
  return <BridgeGuide {...props} destinations={useStoreDestination(store, `episodes:season:${activeSeasonIndex}`)} />;
}

/** Les groupes que le lecteur lie, et leur guide. */
export const PLAYER_GROUP_CONTAINERS: Readonly<Record<string, ComponentType<FocusGroupContainerProps>>> = {
  "player:osd": AutoFocusGuide,
  "player:bar-bridge": BarBridgeGroup,
  "player:skip-island": IslandGroup,
  "upnext:actions": TrapFocusGuide,
  "stillwatching:actions": TrapFocusGuide,
  "loading:screen": LoadingScreenGroup,
  "end:screen": EndScreenGroup,
  // Les deux étages de la fin : rien n'y est aligné, chaque rangée se prend tout entière.
  "end:actions": AutoFocusGuide,
  "end:rating": AutoFocusGuide,
  "trouble:screen": TroubleScreenGroup,
  "tracks:panel": TrapFocusGuide,
  "settings:panel": TrapFocusGuide,
  "episodes:panel": TrapFocusGuide,
  "episodes:seasons": SeasonsGroup,
};

const styles = StyleSheet.create({
  islandExit: { position: "absolute", top: "100%", left: -80, right: 0, height: 140 },
});
