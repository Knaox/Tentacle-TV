import { memo, useCallback, useEffect, useLayoutEffect, useMemo, useRef } from "react";
import { StyleSheet, Text } from "react-native";
import { useTranslation } from "react-i18next";
import Animated, {
  runOnJS,
  useAnimatedReaction,
  useAnimatedRef,
  useAnimatedScrollHandler,
  useAnimatedStyle,
  useSharedValue,
  type SharedValue,
} from "react-native-reanimated";
import { railMaxOffset, railRevealOffset } from "@tentacle-tv/tv-core";
import { useForcedFocusKey } from "../focus/focusPreview";
import { useNavFrame } from "./navFrame";
import { FADE_DISTANCE, ICON_PAD, ITEM, PAD_X, PITCH, listGeometry, slotCount, slotOf } from "./navGeometry";
import { NavItem, type NavItemMode } from "./NavItem";
import type { NavEntry } from "./NavRail";
import { NavScrollIndicator } from "./NavScrollIndicator";
import { RAIL_COLORS } from "./navSkin";
import { navText } from "./navText";

/**
 * La liste de la navigation, sous Rechercher : haute comme ses entrées tant
 * qu'elles tiennent ; au-delà — vingt
 * bibliothèques et plus — elle DÉFILE en suivant le focus, taillée pour la
 * télécommande :
 *
 * - l'entrée focalisée est toujours entière et lisible, jamais au ras du
 *   bord. Au pavé, c'est tvOS qui fait défiler la ScrollView native : il tient
 *   l'entrée à 180 points des bords (mesuré), trouve les entrées hors de
 *   l'écran, et ne laisse pas le focus quitter la liste avant son bout. La
 *   vue ne défile elle-même que là où tvOS ne fait rien — repliée (l'entrée
 *   de la page courante), menu ouvert (l'entrée dont il parle, qui bouge
 *   derrière), focus figé du banc — et le fait à la même marge
 *   (`railRevealOffset`) ;
 * - un fondu en haut et en bas dit qu'il y a plus — seulement du côté où il
 *   y a plus ; il estompe le DESSIN des entrées (opacité, sur le fil de
 *   l'interface), jamais un calque posé dessus, qui masquerait les cibles au
 *   moteur de focus ;
 * - l'indicateur de position, discret, replié comme déplié ;
 * - repliée, la liste montre l'entrée de la page courante.
 *
 * Ce n'est pas une décision de focus — on ne dit jamais OÙ il va — seulement
 * ce que la liste montre quand il y est (cf. `useSectionAnchors`). Au banc, la
 * clé figée est montrée de la même façon, sans animation.
 *
 * Les entrées sont rendues par POSITION (`slot:<i>`), pas par clé : réordonner
 * change ce qu'affiche une case, jamais la vue native qui porte le focus. Une
 * entrée déplacée ne perd donc pas le focus en route.
 */

export interface NavListProps {
  entries: NavEntry[];
  /** L'entrée que précède l'intitulé « Bibliothèques » (`captionIndex`), ou -1. */
  captionAt: number;
  /** La hauteur visible de la liste (`navLayout`). */
  viewport: number;
  /** Toutes les entrées ne tiennent pas : l'indicateur de position paraît. */
  scrolls: boolean;
  activeKey: string;
  heldKey?: string | null;
  movingKey?: string | null;
  onSelect?: (key: string) => void;
  onLongPress?: (key: string) => void;
  onFocusChange?: (key: string, focused: boolean) => void;
  /** Le défilement, partagé avec le rail (l'indication posée à côté d'une entrée le suit). */
  scrollY?: SharedValue<number>;
}

/** Le côté du fondu ne s'allume qu'une fois la liste décollée de ce bord. */
const EDGE_ON = PITCH / 2;
/** Une demande de défilement plus récente que ça est encore en route. */
const IN_FLIGHT_MS = 450;

export const NavList = memo(function NavList(props: NavListProps) {
  const { entries, captionAt, viewport, activeKey, heldKey, movingKey, onFocusChange } = props;
  const { expanded } = useNavFrame();
  const count = slotCount(entries.length, captionAt);
  const G = useMemo(() => listGeometry(viewport), [viewport]);
  const max = railMaxOffset(count, G);
  const forced = useForcedFocusKey();
  const forcedEntry = forced?.startsWith("nav:") ? forced.slice(4) : null;
  const scrollRef = useAnimatedRef<Animated.ScrollView>();
  // Dès le premier rendu, ce qu'on doit voir : la clé figée du banc, l'entrée
  // qu'on déplace ou dont le menu est ouvert, sinon celle de la page courante.
  // Un défilement demandé avant la mise en page du contenu serait perdu.
  const initial = useMemo(() => {
    const shown = forcedEntry ?? movingKey ?? heldKey ?? activeKey;
    return railRevealOffset(slotOf(entries.findIndex((entry) => entry.key === shown), captionAt), 0, count, G);
    // Au montage seulement : la suite passe par `reveal`.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  const own = useSharedValue(initial);
  const scrollY = props.scrollY ?? own;
  useLayoutEffect(() => {
    scrollY.value = initial;
    // Au montage seulement : la suite vient du défilement.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  /** La position RÉELLE, suivie sur le fil de l'interface. */
  const offset = useRef(initial);
  /** La dernière destination demandée, et quand : tant qu'elle est en route, on raisonne depuis elle. */
  const requested = useRef<{ y: number; at: number } | null>(null);
  const keys = useRef(entries.map((entry) => entry.key));
  keys.current = entries.map((entry) => entry.key);
  const geometry = useRef({ ...G, count, captionAt });
  geometry.current = { ...G, count, captionAt };

  const onScroll = useAnimatedScrollHandler((event) => {
    scrollY.value = event.contentOffset.y;
  });
  const remember = useCallback((y: number) => {
    offset.current = y;
    if (requested.current && Math.abs(requested.current.y - y) < 1) requested.current = null;
  }, []);
  useAnimatedReaction(
    () => scrollY.value,
    (y, previous) => {
      if (y !== previous) runOnJS(remember)(y);
    },
  );

  const reveal = useCallback(
    (key: string | null | undefined, animated: boolean) => {
      const index = key ? keys.current.indexOf(key) : -1;
      if (index < 0) return;
      const pending = requested.current;
      const base = pending && Date.now() - pending.at < IN_FLIGHT_MS ? pending.y : offset.current;
      const next = railRevealOffset(slotOf(index, geometry.current.captionAt), base, geometry.current.count, geometry.current);
      if (Math.abs(next - base) < 1) return;
      requested.current = { y: next, at: Date.now() };
      scrollRef.current?.scrollTo({ y: next, animated });
    },
    [scrollRef],
  );
  // Une demande partie avant que le contenu ait sa taille est rejouée.
  const onContentSizeChange = useCallback(() => {
    const pending = requested.current;
    if (pending && Date.now() - pending.at < IN_FLIGHT_MS) scrollRef.current?.scrollTo({ y: pending.y, animated: false });
  }, [scrollRef]);

  // Au banc : la clé figée, montrée sans animation.
  useEffect(() => {
    if (forcedEntry) reveal(forcedEntry, false);
  }, [forcedEntry, reveal]);
  // Repliée : l'entrée de la page courante reste en vue — aussi quand la
  // liste change de hauteur (une bibliothèque arrive, l'élément du profil).
  useEffect(() => {
    if (!expanded && forced === null) reveal(activeKey, true);
  }, [expanded, activeKey, forced, reveal, viewport]);
  // Le menu d'une entrée : elle bouge derrière lui (Monter, Descendre), le
  // focus est dans le menu — la liste la suit. L'entrée qu'on déplace, elle,
  // porte le focus natif : tvOS la suit.
  const heldIndex = heldKey ? entries.findIndex((entry) => entry.key === heldKey) : -1;
  useEffect(() => {
    if (heldIndex >= 0) reveal(heldKey, true);
  }, [heldKey, heldIndex, reveal]);

  return (
    <>
      {props.scrolls ? <NavScrollIndicator count={count} geometry={G} scrollY={scrollY} /> : null}
      <Animated.ScrollView
        ref={scrollRef}
        style={[styles.list, { height: viewport }]}
        contentContainerStyle={styles.content}
        contentOffset={{ x: 0, y: initial }}
        onScroll={onScroll}
        onContentSizeChange={onContentSizeChange}
        scrollEventThrottle={16}
        showsVerticalScrollIndicator={false}
      >
        {/* À plat (`flatMap`) : l'intitulé qui paraît ou s'en va pendant un déplacement
            ne remonte aucune case — celle qui porte le focus natif le garde. */}
        {entries.flatMap((entry, index) => {
          const item = (
            <ListItem
              key={`slot:${index}`}
              slot={slotOf(index, captionAt)}
              entry={entry}
              max={max}
              viewport={viewport}
              scrollY={scrollY}
              active={entry.key === activeKey}
              mode={entry.key === movingKey ? "moving" : entry.key === heldKey ? "held" : null}
              onSelect={props.onSelect}
              onLongPress={props.onLongPress}
              onFocusChange={onFocusChange}
            />
          );
          return index === captionAt ? [<Caption key="caption" slot={index} max={max} viewport={viewport} scrollY={scrollY} />, item] : [item];
        })}
      </Animated.ScrollView>
    </>
  );
});

interface SlotProps {
  slot: number;
  max: number;
  viewport: number;
  scrollY: SharedValue<number>;
}

/** Le fondu d'une case près d'un bord qui cache la suite. */
function useSlotFade({ slot, max, viewport, scrollY }: SlotProps) {
  const center = slot * PITCH + ITEM / 2;
  return useAnimatedStyle(() => {
    const y = scrollY.value;
    const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
    const at = center - y;
    const above = clamp01(y / EDGE_ON);
    const below = clamp01((max - y) / EDGE_ON);
    const top = 1 - above * (1 - clamp01(at / FADE_DISTANCE));
    const bottom = 1 - below * (1 - clamp01((viewport - at) / FADE_DISTANCE));
    return { opacity: top * bottom };
  }, [center, max, viewport]);
}

interface ListItemProps extends SlotProps, Pick<NavListProps, "onSelect" | "onLongPress" | "onFocusChange"> {
  entry: NavEntry;
  active: boolean;
  mode: NavItemMode | null;
}

/** Une case de la liste : son entrée, et son fondu. */
const ListItem = memo(function ListItem({ slot, entry, max, viewport, scrollY, active, mode, onFocusChange, ...item }: ListItemProps) {
  const fade = useSlotFade({ slot, max, viewport, scrollY });
  return (
    <NavItem
      itemKey={entry.key}
      label={entry.label}
      icon={entry.icon}
      active={active}
      mode={mode}
      fade={fade}
      onSelect={item.onSelect}
      onLongPress={item.onLongPress}
      onFocusChange={onFocusChange}
    />
  );
});

/** « Bibliothèques » : une case de texte, jamais focalisable ; repliée, elle ne laisse que son écart. */
const Caption = memo(function Caption(props: SlotProps) {
  const { t } = useTranslation("nav");
  const { openness, labels } = useNavFrame();
  const fade = useSlotFade(props);
  const shown = useAnimatedStyle(() => ({ opacity: Math.min(1, openness.value) }));
  return (
    <Animated.View pointerEvents="none" style={[styles.caption, fade]}>
      {labels ? <Animated.View style={shown}><Text style={[navText.section, { color: RAIL_COLORS.ink3 }]} numberOfLines={1}>{t("libraries")}</Text></Animated.View> : null}
    </Animated.View>
  );
});

const PADS = listGeometry(0);

const styles = StyleSheet.create({
  list: { position: "absolute", left: 0, right: 0, top: 0 },
  content: { paddingTop: PADS.padTop, paddingBottom: PADS.padBottom, paddingLeft: PAD_X, gap: PITCH - PADS.item, alignItems: "flex-start" },
  caption: { height: ITEM, justifyContent: "flex-end", paddingBottom: 10, paddingLeft: ICON_PAD },
});
