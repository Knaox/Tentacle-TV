import { useCallback, useEffect, useRef, useState } from "react";
import { StyleSheet, View, useWindowDimensions, type FlatList } from "react-native";
import { useReducedMotion, type SharedValue } from "react-native-reanimated";

import { Title } from "../text/Title";
import { DarkSkin, Gutter, useGutters, useKitSize } from "../theme";
import { ResumeCard, type FromPicture } from "./cards";
import type { PictureProps, PictureSource } from "./Picture";
import { Rail } from "./Rail";
import { shelfCard } from "./shelfRule";
import type { StillFrame } from "./still";
import { Pips } from "./Pips";

export interface ResumeItem {
  key: string;
  title: string;
  /** Le temps restant, écrit : « Reste 5 min ». */
  left: string;
  picture?: PictureSource | null;
  /** L'instant quitté, quand le titre a des planches de vignettes. */
  still?: StillFrame | null;
  focus?: PictureProps["focus"];
  /** `media:<id>`. */
  origin?: string;
  /** De 0 à 1. */
  progress: number;
  /** Ce que lit VoiceOver sur la fiche choisie : « Reprendre Spring ». Sur les autres, le nom seul : un appui les choisit. */
  spoken?: string;
}

export interface ResumeShelfProps<T extends ResumeItem> {
  /** « Là où vous en étiez ». */
  title: string;
  items: readonly T[];
  /** Celui que montre la scène au-dessus : il porte le liseré, et la rangée va à lui. -1 : la scène montre autre chose. */
  current: number;
  /** Combien de pages a la scène, pour les points ; d'office, une par fiche. 0 : la scène a les siens. */
  pages?: number;
  /** La place du doigt sur la scène (`ScenePager`) : les points la suivent. */
  place: SharedValue<number>;
  /** Un appui sur une fiche la CHOISIT (la scène passe à elle) ; sur celle qui l'est déjà, `onPlay`. */
  onPress: (item: T) => void;
  /** REPREND le film. */
  onPlay: (item: T) => void;
  /** Le doigt se pose sur une fiche : le film se prépare. */
  onPressIn?: (item: T) => void;
  /** Ouvre sa feuille, et son nom pour VoiceOver. */
  onLongPress: (item: T, from: FromPicture) => void;
  holdLabel: string;
}

/** La rangée posée au bas de la scène de l'accueil : la scène et elle ne font qu'un. */
export function ResumeShelf<T extends ResumeItem>({ title, items, current, pages = items.length, place, onPress, onPlay, onPressIn, onLongPress, holdLabel }: ResumeShelfProps<T>) {
  const { pad, width } = useKitSize();
  const { left } = useGutters();
  const { card, gap } = useResumeShelf();
  const still = useReducedMotion();
  const list = useRef<FlatList<T>>(null);
  // Jusqu'où l'on a regardé : les cartes montées d'avance ne lisent pas leur planche (1 à 2 Mo). D'abord, celles que l'écran montre.
  const [reach, setReach] = useState(() => Math.ceil((width - left) / (card + gap)));
  const seen = useCallback((last: number) => setReach((was) => Math.max(was, last + 1)), []);
  useEffect(() => {
    if (current >= 0 && current < items.length) list.current?.scrollToIndex({ index: Math.max(0, current - 1), viewOffset: left, animated: !still });
  // La choisie se pose en deuxième place : celle d'avant reste sous l'œil, et choisir une fiche visible ne déplace rien pour rien.
  // Au changement de page seulement : une liste relue ne ramène pas la rangée sous le doigt.
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [current]);
  const render = useCallback((item: T, index: number) => (
    <ResumeCard
      title={item.title} note={item.left} spoken={index === current ? item.spoken : undefined} picture={item.picture} still={item.still} stillNear={index < reach} focus={item.focus} origin={item.origin} progress={item.progress}
      current={index === current} chooses width={card} holdLabel={holdLabel}
      onPress={() => (index === current ? onPlay : onPress)(item)} onPressIn={onPressIn && (() => onPressIn(item))} onLongPress={(from) => onLongPress(item, from)}
    />
  ), [current, reach, card, holdLabel, onPress, onPlay, onPressIn, onLongPress]);
  return (
    <DarkSkin>
      <Gutter style={[st.shelf, { bottom: pad ? 20 : 10 }]}>
        <View style={st.head}>
          <Title size={pad ? "section" : "item"} lines={1} style={st.title}>{title}</Title>
          <Pips count={pages} place={place} />
        </View>
        <Rail listRef={list} onSeen={seen} items={items} keyOf={keyOf} itemWidth={card} gap={gap} render={render} />
      </Gutter>
    </DarkSkin>
  );
}

const keyOf = (item: ResumeItem) => item.key;

/** La taille de texte du système que suivent les mots du kit, au plus. */
const TEXT_MAX = 1.35;

/**
 * La taille des fiches, et la place (`room`) que prend la rangée au bas de la scène : le texte de la scène se pose au-dessus.
 * Deux fiches entières sur un téléphone et un bout de la troisième : on choisit d'un coup d'œil, et aucune ne paraît coupée.
 */
export function useResumeShelf(): { card: number; gap: number; room: number } {
  const { pad, wide, width } = useKitSize();
  const { left, right } = useGutters();
  const { fontScale } = useWindowDimensions();
  const gap = pad ? 16 : 12;
  // Couchée, une tablette en montre cinq, au point près.
  const card = wide ? (width - left - right - gap * 4) / 5 : shelfCard(width - left, gap, pad ? 196 : 158);
  const words = Math.max(0, Math.min(TEXT_MAX, fontScale) - 1) * 66;
  return { card, gap, room: Math.round((pad ? 156 : 124) + (card * 9) / 16 + words) };
}

const st = StyleSheet.create({
  shelf: { position: "absolute", left: 0, right: 0 },
  head: { flexDirection: "row", alignItems: "center", gap: 12, marginBottom: 11 },
  title: { flex: 1 },
});
