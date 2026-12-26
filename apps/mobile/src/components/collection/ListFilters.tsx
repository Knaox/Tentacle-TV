/** Ce qu'une liste met de plus dans « Trier et filtrer » : y chercher, le type, ce qui est sur le serveur, la vue, la sélection. */
import { memo, useEffect, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { FieldPlate } from "@/components/search/FieldPlate";
import { Lines, Row, SearchField, Segmented, SwitchRow } from "@/kit";
import { Block } from "@/components/filters/FilterSheet";
import type { ListPage } from "./useListPage";

interface ListFiltersProps {
  page: ListPage;
  name: string;
  /** La vue en grille ; absente là où il n'y en a qu'une. */
  grid?: { on: boolean; set: (on: boolean) => void };
  onSelect: () => void;
}

/** La liste est en mémoire : la frappe se suit de près. */
const DEBOUNCE_MS = 180;

export const ListFilters = memo(function ListFilters({ page, name, grid, onSelect }: ListFiltersProps) {
  const { t } = useTranslation(["common", "library", "mue", "search", "watchlist"]);
  const { data, browse, kind, setKind, presence, setPresence } = page;
  const { apply } = browse;
  const asked = browse.state?.search ?? "";
  const [text, setText] = useState(asked);
  const told = useRef(asked);
  useEffect(() => {
    if (told.current === text.trim()) return undefined;
    const timer = setTimeout(() => {
      told.current = text.trim();
      apply({ kind: "setSearch", value: told.current });
    }, DEBOUNCE_MS);
    return () => clearTimeout(timer);
  }, [text, apply]);
  const away = data?.presence.onDemandTotal ?? 0;
  return (
    <View>
      <FieldPlate sheet style={st.search}><SearchField value={text} onChange={setText} placeholder={t("common:searchInLibrary", { name })} clearLabel={t("search:clear")} autoCorrect={false} /></FieldPlate>
      <Block title={t("library:contentType")}>
        <Segmented
          label={t("library:contentType")} value={kind} onChange={setKind}
          options={[{ key: "all", label: t("common:allFilter") }, { key: "Movie", label: t("common:moviesFilter") }, { key: "Series", label: t("common:seriesFilter") }]}
        />
      </Block>
      {away > 0 ? (
        <Block title={t("library:where")}>
          <Segmented
            label={t("library:where")} value={presence} onChange={setPresence}
            options={[{ key: "all", label: t("mue:library.presenceAll") }, { key: "server", label: t("mue:library.presenceServer") }, { key: "onDemand", label: t("mue:library.presenceOnDemand") }]}
          />
        </Block>
      ) : null}
      <View style={st.panel}>
        <Lines>
          {grid ? <SwitchRow icon="squares_four-regular" title={t("library:asGrid")} on={grid.on} onChange={grid.set} /> : null}
          <Row icon="check_square-regular" title={t("library:selectMany")} onPress={onSelect} />
        </Lines>
      </View>
    </View>
  );
});

const st = StyleSheet.create({ search: { marginTop: 18 }, panel: { marginTop: 22 } });
