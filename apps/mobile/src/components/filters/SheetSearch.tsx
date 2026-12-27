/** « Rechercher ici », en tête de « Trier et filtrer » : le champ filtre la liste, la suite de la page répond derrière. */
import { memo, useEffect, useRef, useState } from "react";
import { StyleSheet } from "react-native";
import { useTranslation } from "react-i18next";
import { FieldPlate } from "@/components/search/FieldPlate";
import { SearchField } from "@/kit";
import type { Browse } from "./useBrowse";

interface SheetSearchProps {
  browse: Browse;
  /** Le nom de ce où l'on cherche. */
  name: string;
  /** La fin d'une rafale de frappe : court quand la liste est en mémoire, plus long quand Jellyfin cherche. */
  wait: number;
  onSubmit?: () => void;
}

export const SheetSearch = memo(function SheetSearch({ browse, name, wait, onSubmit }: SheetSearchProps) {
  const { t } = useTranslation(["common", "search"]);
  const { apply } = browse;
  const asked = browse.state?.search ?? "";
  const [text, setText] = useState(asked);
  const told = useRef(asked);
  useEffect(() => {
    if (told.current === text.trim()) return undefined;
    const timer = setTimeout(() => {
      told.current = text.trim();
      apply({ kind: "setSearch", value: told.current });
    }, text === "" ? 0 : wait);
    return () => clearTimeout(timer);
  }, [text, apply, wait]);
  // Retirée d'ailleurs (« Réinitialiser »), la recherche s'efface aussi du champ.
  useEffect(() => {
    if (asked !== "" || told.current === "") return;
    told.current = "";
    setText("");
  }, [asked]);
  return (
    <FieldPlate sheet style={st.search}>
      <SearchField value={text} onChange={setText} placeholder={t("common:searchInLibrary", { name })} clearLabel={t("search:clear")} autoCorrect={false} onSubmitEditing={onSubmit} />
    </FieldPlate>
  );
});

const st = StyleSheet.create({ search: { marginTop: 18 } });
