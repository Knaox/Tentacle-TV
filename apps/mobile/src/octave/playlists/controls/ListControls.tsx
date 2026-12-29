/**
 * Octave mobile — chercher, trier et filtrer une liste de titres : une rangée de puces, et le champ seulement quand on cherche. Le
 * tri est un menu qui sort de sa puce. « 12 sur 80 » quand la liste est réduite, et pourquoi l'ordre ne se change pas alors.
 */
import { memo, useEffect, useRef, useState, useTransition } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Chip, SearchField, Txt, useGutters } from "@/kit";
import { Menu, type MenuItem } from "@/kit/shell";
import type { ListTools } from "../data/useListPage";

export const ListControls = memo(function ListControls({ tools }: { tools: ListTools }) {
  const { query, setQuery, filter, filters, setFilter, sort, direction, directions, sorts, onSort, count, total, block } = tools;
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
    startTransition(() => setQuery(value));
  };
  const toggleSearch = () => {
    if (searching) type("");
    setSearching(!searching);
  };
  const items: MenuItem[] = [
    ...sorts.map((one) => ({ key: one, title: t(`listOrder.sort.${one}`), on: sort === one, onPress: () => onSort(one) })),
    // Les deux sens du tri choisi, celui d'office d'abord ; un ordre à soi n'en a pas.
    ...directions.map((way, i) => ({
      key: `to:${way}`, title: t(`listOrder.direction.${sort}.${way}`), on: direction === way, apart: i === 0, onPress: () => onSort(sort, way),
    })),
  ];
  const said = [count !== total ? t("listOrder.count", { count, total }) : null, block && block !== "loading" ? t(`listOrder.blocked.${block}`) : null].filter(Boolean).join(" · ");
  return (
    <View style={st.controls}>
      <ScrollView
        horizontal showsHorizontalScrollIndicator={false} keyboardShouldPersistTaps="handled"
        style={{ marginLeft: -left, marginRight: -right }} contentContainerStyle={{ gap: 8, paddingLeft: left, paddingRight: right }}
      >
        <View ref={anchor} collapsable={false}><Chip icon="arrows_down_up-regular" onPress={() => setSorting(true)}>{t(`listOrder.sort.${sort}`)}</Chip></View>
        <Chip icon="magnifying_glass-regular" on={searching} onPress={toggleSearch}>{t("nav.search")}</Chip>
        {filters.length > 1 ? filters.map((one) => <Chip key={one} on={filter === one} onPress={() => setFilter(one)}>{t(`listOrder.filter.${one}`)}</Chip>) : null}
      </ScrollView>
      {searching ? <SearchField autoFocus value={text} onChange={type} placeholder={t("listOrder.searchPlaceholder")} clearLabel={t("listOrder.clearSearch")} autoCapitalize="none" /> : null}
      {said ? <Txt kind="note" tone="ink3" accessibilityLiveRegion="polite">{said}</Txt> : null}
      <Menu anchor={anchor} visible={sorting} onClose={() => setSorting(false)} title={t("listOrder.sortMenu")} items={items} />
    </View>
  );
});

const st = StyleSheet.create({ controls: { gap: 12, marginBottom: 12 } });
