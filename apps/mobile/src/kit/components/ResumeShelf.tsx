import { useCallback, useEffect, useRef } from "react";
import { StyleSheet, View, type FlatList } from "react-native";
import { useReducedMotion, type SharedValue } from "react-native-reanimated";

import { Title } from "../text/Title";
import { DarkSkin, Gutter, useGutters, useKitSize } from "../theme";
import { ResumeCard, type FromPicture } from "./cards";
import type { PictureProps, PictureSource } from "./Picture";
import { Rail } from "./Rail";
import type { StillFrame } from "./still";
import { Pips } from "./ScenePager";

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
  /** Ce que lit VoiceOver : « Reprendre Spring ». */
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
  /** REPREND le film. */
  onPress: (item: T, from: FromPicture) => void;
  /** Le doigt se pose sur une fiche : le film se prépare. */
  onPressIn?: (item: T) => void;
  /** Ouvre sa feuille, et son nom pour VoiceOver. */
  onLongPress: (item: T, from: FromPicture) => void;
  holdLabel: string;
}

/** La rangée posée au bas de la scène de l'accueil : la scène et elle ne font qu'un. */
export function ResumeShelf<T extends ResumeItem>({ title, items, current, pages = items.length, place, onPress, onPressIn, onLongPress, holdLabel }: ResumeShelfProps<T>) {
  const { pad, wide, width } = useKitSize();
  const { left, right } = useGutters();
  const still = useReducedMotion();
  const list = useRef<FlatList<T>>(null);
  const gap = pad ? 16 : 12;
  // Couchée, une tablette en montre cinq, au point près.
  const card = pad ? (wide ? (width - left - right - gap * 4) / 5 : 188) : 152;
  useEffect(() => {
    if (current >= 0 && current < items.length) list.current?.scrollToIndex({ index: current, viewOffset: left, animated: !still });
  // Au changement de page seulement : une liste relue ne ramène pas la rangée sous le doigt.
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [current]);
  const render = useCallback((item: T, index: number) => (
    <ResumeCard
      title={item.title} note={item.left} spoken={item.spoken} picture={item.picture} still={item.still} focus={item.focus} origin={item.origin} progress={item.progress}
      current={index === current} width={card} holdLabel={holdLabel}
      onPress={(from) => onPress(item, from)} onPressIn={onPressIn && (() => onPressIn(item))} onLongPress={(from) => onLongPress(item, from)}
    />
  ), [current, card, holdLabel, onPress, onPressIn, onLongPress]);
  return (
    <DarkSkin>
      <Gutter style={[st.shelf, { bottom: pad ? 20 : 10 }]}>
        <View style={st.head}>
          <Title size={pad ? "section" : "item"} lines={1} style={st.title}>{title}</Title>
          <Pips count={pages} place={place} />
        </View>
        <Rail listRef={list} items={items} keyOf={keyOf} itemWidth={card} gap={gap} render={render} />
      </Gutter>
    </DarkSkin>
  );
}

const keyOf = (item: ResumeItem) => item.key;

/** La place que prend la rangée au bas de la scène : le texte de la scène se pose au-dessus. */
export const RESUME_SHELF = { phone: 198, pad: 256 } as const;

const st = StyleSheet.create({
  shelf: { position: "absolute", left: 0, right: 0 },
  head: { flexDirection: "row", alignItems: "center", gap: 12, marginBottom: 11 },
  title: { flex: 1 },
});
