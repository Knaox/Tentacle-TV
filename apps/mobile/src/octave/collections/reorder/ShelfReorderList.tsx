/**
 * Octave mobile — le mode « RÉORDONNER » d'une section de la bibliothèque : la grille cède la place à des lignes à poignée. Chaque
 * lâcher part au serveur (le geste partagé `shelf.move`, optimiste, le dernier gagne) : « Terminé », dans l'en-tête, ne fait que
 * refermer. Au lecteur d'écran, « Monter » et « Descendre ».
 */
import { useCallback, type ReactElement } from "react";
import { AccessibilityInfo, StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { GiantTitle, Txt, useSettledColor } from "@/kit";
import { PullGuard } from "@/kit/navigation/PullGuard";
import type { OctavePageScroll } from "../../layout/useOctavePageScroll";
import { usePageRoom } from "../../pages/ui/MusicPage";
import { ReorderList, type ReorderSlot } from "../../reorder/ReorderList";
import { SHELF_REORDER_ROW_HEIGHT, ShelfReorderRow } from "./ShelfReorderRow";

export interface ShelfReorderItem {
  key: string;
  name: string;
  subtitle: string | null;
  art: ReactElement;
}

interface Props {
  items: readonly ShelfReorderItem[];
  title: string;
  scroll: OctavePageScroll;
  onMove: (key: string, to: number) => void;
}

const keyOf = (item: ShelfReorderItem) => item.key;
const renderRow = (item: ShelfReorderItem, _index: number, slot: ReorderSlot) => <ShelfReorderRow name={item.name} subtitle={item.subtitle} art={item.art} slot={slot} />;

export function ShelfReorderList({ items, title, scroll, onMove }: Props) {
  const { t } = useTranslation("musicFavorites");
  const { t: tl } = useTranslation("musicLists");
  const room = usePageRoom(false);
  const lifted = useSettledColor("bg2");
  const move = useCallback((from: number, to: number) => { const item = items[from]; if (item) onMove(item.key, to); }, [items, onMove]);
  const announce = useCallback((from: number, to: number) => {
    AccessibilityInfo.announceForAccessibility(t("reorder.moved", { name: items[from]?.name ?? "", position: to + 1, total: items.length }));
  }, [items, t]);
  return (
    <ReorderList
      data={items} keyOf={keyOf} rowHeight={SHELF_REORDER_ROW_HEIGHT} renderRow={renderRow} onMove={move} onStepped={announce} liftedBackground={lifted}
      scrollY={scroll.scrollY} handlers={scroll.handlers} listRef={scroll.ref} guard={PullGuard} scrollProps={{ contentContainerStyle: room, showsVerticalScrollIndicator: false }}
      edgeInsets={{ top: room.paddingTop, bottom: Math.max(0, room.paddingBottom - 24) }}
      header={<View style={st.head}><GiantTitle size="page" max={46}>{title}</GiantTitle><Txt kind="note" tone="ink2">{tl("shelfHint")}</Txt></View>}
    />
  );
}

const st = StyleSheet.create({ head: { gap: 8, marginBottom: 14 } });
