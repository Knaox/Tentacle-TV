/**
 * Octave mobile — chercher, trier et filtrer une liste de titres : une rangée de puces, et le champ seulement quand on cherche. Le
 * tri est un menu qui sort de sa puce. « 12 sur 80 » quand la liste est réduite, et pourquoi l'ordre ne se change pas alors.
 */
import { memo, useEffect, useRef, useState, useTransition } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { ReorderBlock } from "@tentacle-tv/api-client";
import { defaultDirection, type MusicListDirection, type MusicListPrefs, type MusicListSortKey } from "@tentacle-tv/shared/music";
import type { ListFilter } from "@tentacle-tv/shared/octave";
import { Chip, SearchField, Txt, useGutters } from "@/kit";
import { Menu, type MenuItem } from "@/kit/shell";

interface Props {
  query: string;
  onQuery: (query: string) => void;
  filter: ListFilter;
  filters: readonly ListFilter[];
  onFilter: (filter: ListFilter) => void;
  prefs: MusicListPrefs;
  sorts: readonly MusicListSortKey[];
  onSort: (sort: MusicListSortKey, direction: MusicListDirection) => void;
  shown: number;
  total: number;
  block: ReorderBlock | null;
}

const DIRECTIONS: readonly MusicListDirection[] = ["asc", "desc"];

export const ListControls = memo(function ListControls({ query, onQuery, filter, filters, onFilter, prefs, sorts, onSort, shown, total, block }: Props) {
  const { t } = useTranslation("music");
  const { left, right } = useGutters();
  const anchor = useRef<View>(null);
  const [sorting, setSorting] = useState(false);
  const [searching, setSearching] = useState(query !== "");
  const [text, setText] = useState(query);
  const [, startTransition] = useTransition();
  // « Tout afficher » (la liste remise à zéro ailleurs) vide aussi le champ.
  useEffect(() => { if (query === "") setText(""); }, [query]);
  // La frappe se voit tout de suite ; la liste se refiltre en transition (jamais une touche retenue).
  const type = (value: string) => {
    setText(value);
    startTransition(() => onQuery(value));
  };
  const toggleSearch = () => {
    if (searching) type("");
    setSearching(!searching);
  };
  const first = defaultDirection(prefs.sort);
  const items: MenuItem[] = [
    ...sorts.map((sort) => ({ key: sort, title: t(`listOrder.sort.${sort}`), on: prefs.sort === sort, onPress: () => onSort(sort, prefs.sort === sort ? prefs.direction : defaultDirection(sort)) })),
    // Les deux sens du tri choisi, celui d'office d'abord ; un ordre à soi n'en a pas.
    ...(prefs.sort === "custom" ? [] : [first, ...DIRECTIONS.filter((one) => one !== first)].map((direction, i) => ({
      key: `to:${direction}`, title: t(`listOrder.direction.${prefs.sort}.${direction}`), on: prefs.direction === direction, apart: i === 0, onPress: () => onSort(prefs.sort, direction),
    }))),
  ];
  const said = [shown !== total ? t("listOrder.count", { count: shown, total }) : null, block && block !== "loading" ? t(`listOrder.blocked.${block}`) : null].filter(Boolean).join(" · ");
  return (
    <View style={st.controls}>
      <ScrollView
        horizontal showsHorizontalScrollIndicator={false} keyboardShouldPersistTaps="handled"
        style={{ marginLeft: -left, marginRight: -right }} contentContainerStyle={{ gap: 8, paddingLeft: left, paddingRight: right }}
      >
        <View ref={anchor} collapsable={false}><Chip icon="arrows_down_up-regular" onPress={() => setSorting(true)}>{t(`listOrder.sort.${prefs.sort}`)}</Chip></View>
        <Chip icon="magnifying_glass-regular" on={searching} onPress={toggleSearch}>{t("nav.search")}</Chip>
        {filters.length > 1 ? filters.map((one) => <Chip key={one} on={filter === one} onPress={() => onFilter(one)}>{t(`listOrder.filter.${one}`)}</Chip>) : null}
      </ScrollView>
      {searching ? <SearchField autoFocus value={text} onChange={type} placeholder={t("listOrder.searchPlaceholder")} clearLabel={t("listOrder.clearSearch")} autoCapitalize="none" /> : null}
      {said ? <Txt kind="note" tone="ink3" accessibilityLiveRegion="polite">{said}</Txt> : null}
      <Menu anchor={anchor} visible={sorting} onClose={() => setSorting(false)} title={t("listOrder.sortMenu")} items={items} />
    </View>
  );
});

const st = StyleSheet.create({ controls: { gap: 12, marginBottom: 12 } });
