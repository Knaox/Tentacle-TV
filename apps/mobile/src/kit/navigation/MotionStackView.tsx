/**
 * La pile à l'écran : elle suit l'état d'expo-router, garde les écrans qui partent le temps de leur
 * retour, et donne à chacun son départ et son arrivée. La règle de qui se montre est dans `scenes.ts`.
 */
import { useCallback, useLayoutEffect, useMemo, useRef, useState, type ReactElement } from "react";
import { StyleSheet, View } from "react-native";
import { useSafeAreaFrame, useSafeAreaInsets } from "react-native-safe-area-context";
import { runOnJS, runOnUI } from "react-native-reanimated";
import { StackActions, type NavigationHelpers, type ParamListBase, type Route } from "@react-navigation/native";
import { fadeTo, isCalm, springTo, TIME } from "../motion";
import { takeNextHow } from "./nextTransition";
import { origins } from "./originRegistry";
import { createEntry, type MotionEntry } from "./motionEntry";
import { focusedLeaf } from "./focusedLeaf";
import { resolveMotion, type MotionStackEvents, type MotionStackOptions, type MotionStackState } from "./motionTypes";
import { dropScenes, reconcileScenes, STILL, topScene, type Scene } from "./scenes";
import { ScreenCard } from "./ScreenCard";
import { ScreenPile } from "./ScreenSlot";
import { useScreenHandle } from "./screenContext";
import { stageGround } from "./stageFrame";
import type { PullCallbacks } from "./usePull";
import { restingRect, type MotionMode, type Stage } from "./zoomGeometry";

type StackRoute = Route<string>;
interface Descriptor { options: MotionStackOptions; render: () => ReactElement }

interface Props {
  state: MotionStackState;
  descriptors: Record<string, Descriptor>;
  navigation: NavigationHelpers<ParamListBase, MotionStackEvents>;
}

interface Snapshot { routes: readonly StackRoute[]; scenes: Scene<StackRoute>[]; change: typeof STILL }

/** Tout le verre : la hauteur de la fenêtre, sur Android, oublie la barre d'état. */
function useStage(): Stage {
  const { width, height } = useSafeAreaFrame();
  const insets = useSafeAreaInsets();
  const corner = insets.top >= 44 ? 50 : 30;
  return useMemo(() => ({ width, height, corner }), [width, height, corner]);
}

/**
 * Quand ce qu'on vient d'allumer est vraiment à l'écran : deux images comptées par le fil d'affichage. La carte ne se
 * cache qu'alors, sous l'écran qui grandit et la couvre toujours ; plus tôt, sa place restait vide un instant.
 */
function afterShown(run: () => void) {
  runOnUI(() => {
    "worklet";
    requestAnimationFrame(() => {
      requestAnimationFrame(() => { runOnJS(run)(); });
    });
  })();
}

export function MotionStackView({ state, descriptors, navigation }: Props) {
  const stage = useStage();
  const nested = useScreenHandle() !== null;
  const entries = useRef(new Map<string, MotionEntry>()).current;
  const kept = useRef(new Map<string, Descriptor>()).current;
  const latest = useRef(state);
  latest.current = state;

  const [snapshot, setSnapshot] = useState<Snapshot>(() => ({ routes: state.routes, ...reconcileScenes<StackRoute>([], state.routes) }));
  let current = snapshot;
  if (snapshot.routes !== state.routes) {
    current = { routes: state.routes, ...reconcileScenes(snapshot.scenes, state.routes) };
    setSnapshot(current);
  }
  const { scenes, change } = current;

  const descriptorOf = (key: string): Descriptor | undefined => {
    const fresh = descriptors[key];
    if (fresh) kept.set(key, fresh);
    return fresh ?? kept.get(key);
  };

  const optionsOf = (key: string): MotionStackOptions => descriptorOf(key)?.options ?? {};

  const entryOf = (route: StackRoute, index: number): MotionEntry => {
    const known = entries.get(route.key);
    if (known) return known;
    const options = optionsOf(route.key);
    const quiet = (route.params as Record<string, unknown> | undefined)?.__internal_expo_router_no_animation !== undefined;
    const { mode } = quiet ? { mode: "none" as MotionMode } : resolveMotion(options, index === 0);
    const opening = change.opening === route.key;
    let source: Parameters<typeof createEntry>[5] = { origin: null, image: null, standIn: null, radius: 12 };
    let rect = restingRect(stage);
    if (opening && mode === "zoom" && !change.replaces) {
      const below = topScene(snapshot.scenes)?.route;
      const scope = below ? focusedLeaf(below) : null;
      const id = options.origin?.((route.params ?? {}) as Record<string, unknown>) ?? null;
      const found = origins.departure(id, scope, stage, Date.now());
      // Mouvement réduit : la page fond, telle quelle ; aucune image ne grandit et sa carte ne se cache pas.
      if (found && isCalm()) source = { ...source, standIn: found.origin.image };
      else if (found) {
        const { uid, image, radius } = found.origin;
        rect = found.rect;
        source = { origin: { uid, id, scope }, image, standIn: image, radius };
      } else if (!isCalm()) source = { ...source, origin: { uid: 0, id, scope } };
    }
    const entry = createEntry(route.key, mode, rect, !opening, quiet || options.motion === "none", source, options.scene === true);
    entries.set(route.key, entry);
    return entry;
  };

  const emit = useCallback((type: keyof MotionStackEvents, closing: boolean, target: string) => {
    navigation.emit({ type, data: { closing }, target });
  }, [navigation]);

  /** Un mouvement est fini : on retire ce qu'il a caché ou refermé. */
  const finish = useCallback((key: string) => {
    const entry = entries.get(key);
    if (!entry) return;
    const live = latest.current.routes.some((r) => r.key === key);
    if (entry.thrown && live) {
      entry.away = true;
      return;
    }
    emit("transitionEnd", !live, key);
    if (!live && entry.origin) origins.get(entry.origin.uid)?.setHidden(false);
    setSnapshot((now) => {
      const rest = dropScenes(now.scenes, key);
      const alive = new Set(rest.map((s) => s.route.key));
      for (const known of entries.keys()) if (!alive.has(known)) { entries.delete(known); kept.delete(known); }
      return { ...now, scenes: rest, change: STILL };
    });
  }, [entries, kept, emit]);

  /** Où l'image doit se ranger : sa carte, remesurée ; sinon sous l'écran. */
  const aim = useCallback((entry: MotionEntry) => {
    if (entry.mode !== "zoom") return;
    const routes = latest.current.routes;
    const at = routes.findIndex((r) => r.key === entry.key);
    const below = at > 0 ? routes[at - 1] : at < 0 ? routes.at(-1) : undefined;
    const scope = below ? focusedLeaf(below) : null;
    const found = origins.arrival(entry.origin, scope, entry.origin?.id ?? null, stage);
    if (!found) {
      // Sa carte n'est plus là où la ranger : on la rend tout de suite, sa place ne reste pas vide.
      if (entry.origin) origins.get(entry.origin.uid)?.setHidden(false);
      entry.rect.value = restingRect(stage);
      return;
    }
    if (entry.origin && found.origin.uid !== entry.origin.uid) {
      origins.get(entry.origin.uid)?.setHidden(false);
      entry.origin = { ...entry.origin, uid: found.origin.uid };
      found.origin.setHidden(true);
    }
    entry.rect.value = found.rect;
  }, [stage]);

  const open = useCallback((entry: MotionEntry, replaces: boolean) => {
    const asked = takeNextHow();
    // Remplacer (vidéo et musique, l'épisode suivant) : un fondu, même pour une racine, qui n'a pas de mouvement à elle.
    const how: MotionMode = entry.still ? "none" : replaces ? "fade" : entry.mode === "none" ? "none" : isCalm() ? "fade" : asked ?? entry.mode;
    const { key, settled } = entry;
    if (how === "none") {
      entry.p.value = 1;
      settled.value = 1;
      finish(key);
      return;
    }
    emit("transitionStart", false, key);
    entry.how.value = how;
    const done = (finished?: boolean) => {
      "worklet";
      if (!finished) return;
      settled.value = 1;
      runOnJS(finish)(key);
    };
    const { lit, departure } = entry;
    departure.then(() => {
      if (entry.cover.leaving.value) return;
      lit.value = 1;
      afterShown(() => {
        if (entry.origin?.uid && !entry.cover.leaving.value && entries.get(key) === entry) origins.get(entry.origin.uid)?.setHidden(true);
      });
      entry.p.value = how === "fade" ? fadeTo(1, TIME.tab, done) : springTo(1, how === "slide" ? "slide" : "open", { onDone: done });
    });
    departure.ask(how === "zoom" && entry.image !== null);
  }, [entries, emit, finish]);

  const close = useCallback((entry: MotionEntry) => {
    const asked = takeNextHow();
    const { key } = entry;
    if (entry.away) { finish(key); return; }
    if (entry.thrown) return;
    emit("transitionStart", true, key);
    entry.cover.leaving.value = true;
    const how: MotionMode = isCalm() && entry.mode !== "none" ? "fade" : asked ?? entry.mode;
    if (how === "none") { finish(key); return; }
    aim(entry);
    entry.settled.value = 0;
    entry.how.value = how;
    const done = (finished?: boolean) => {
      "worklet";
      if (finished) runOnJS(finish)(key);
    };
    if (how === "fade") { entry.p.value = fadeTo(0, TIME.fade, done); return; }
    entry.driftX.value = springTo(0, "drift", { precision: 0.3 });
    entry.driftY.value = springTo(0, "drift", { precision: 0.3 });
    entry.p.value = springTo(0, how === "slide" ? "slideClose" : "close", { precision: 0.002, onDone: done });
  }, [aim, emit, finish]);

  useLayoutEffect(() => {
    const opened = change.opening ? entries.get(change.opening) : undefined;
    if (opened) open(opened, change.replaces);
    const closed = change.closing ? entries.get(change.closing) : undefined;
    if (closed) close(closed);
    // Un changement ne se joue qu'une fois : `open` et `close` ne le relancent pas quand l'écran tourne.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [change]);

  const active = topScene(scenes)?.route.key;
  const built = scenes.map((scene, index) => ({ scene, entry: entryOf(scene.route, index) }));

  return (
    <View ref={nested ? undefined : stageGround} collapsable={false} style={styles.pile}>
      <ScreenPile>
        {built.map(({ scene, entry }, index) => {
          const { key } = scene.route;
          const options = optionsOf(key);
          return (
            <SceneCard
              key={key}
              entry={entry}
              above={built.slice(index + 1).map((b) => b.entry.cover)}
              active={key === active}
              root={index === 0}
              stage={stage}
              options={options}
              // Pendant qu'il se referme, un écran couché garde l'orientation : l'app ne tourne qu'après.
              orientation={optionsOf(scenes.at(-1)?.route.key ?? key).orientation ?? options.orientation}
              navigation={navigation}
              stackKey={state.key}
              aim={aim}
              finish={finish}
            >
              {descriptorOf(key)?.render()}
            </SceneCard>
          );
        })}
      </ScreenPile>
    </View>
  );
}

interface SceneCardProps extends Omit<Parameters<typeof ScreenCard>[0], "motion" | "contentStyle" | "callbacks" | "back"> {
  options: MotionStackOptions;
  navigation: Props["navigation"];
  stackKey: string;
  aim: (entry: MotionEntry) => void;
  finish: (key: string) => void;
}

/** Donne à la carte des propriétés stables : elle ne se rend que quand SON écran change. */
function SceneCard({ options, navigation, stackKey, aim, finish, above, entry, root, children, ...rest }: SceneCardProps) {
  const covers = useRef(above);
  if (covers.current.length !== above.length || covers.current.some((e, i) => e !== above[i])) covers.current = above;

  const { mode, edge, pull } = resolveMotion(options, root);
  const motion = useMemo(() => ({ mode: root ? mode : entry.mode, edge, pull }), [root, mode, entry.mode, edge, pull]);

  const back = useCallback(() => {
    navigation.dispatch({ ...StackActions.pop(), source: entry.key, target: stackKey });
  }, [navigation, entry.key, stackKey]);

  const callbacks = useMemo<PullCallbacks>(() => ({
    onGrab: () => aim(entry),
    onThrow: () => {
      entry.thrown = true;
      navigation.emit({ type: "transitionStart", data: { closing: true }, target: entry.key });
      back();
    },
    onAway: () => finish(entry.key),
  }), [aim, finish, entry, navigation, back]);

  return (
    <ScreenCard {...rest} entry={entry} root={root} above={covers.current} motion={motion} contentStyle={options.contentStyle} callbacks={callbacks} back={back}>
      {children}
    </ScreenCard>
  );
}

const styles = StyleSheet.create({
  // Ce qu'on voit autour d'une page qui recule : le noir de l'appareil, en clair comme en sombre.
  pile: { flex: 1, backgroundColor: "#000", overflow: "hidden" },
});
