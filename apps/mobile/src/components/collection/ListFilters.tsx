/** Ce qu'une liste met de plus dans « Trier et filtrer » : y chercher, le type, ce qui est sur le serveur, la vue, la sélection. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Lines, Row, Segmented, SwitchRow } from "@/kit";
import { Block } from "@/components/filters/FilterSheet";
import { SheetSearch } from "@/components/filters/SheetSearch";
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
  const { t } = useTranslation(["common", "library", "mue", "watchlist"]);
  const { data, browse, kind, setKind, presence, setPresence } = page;
  const away = data?.presence.onDemandTotal ?? 0;
  return (
    <View>
      <SheetSearch browse={browse} name={name} wait={DEBOUNCE_MS} />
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

const st = StyleSheet.create({ panel: { marginTop: 22 } });
