/** « Rechercher ici » : le champ qui filtre CETTE bibliothèque ; la suite de la page répond à mesure qu'on tape. */
import { memo, useEffect, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { FieldPlate } from "@/components/search/FieldPlate";
import { RoundButton, SearchField } from "@/kit";

/** Le moteur cherche chez Jellyfin : on attend la fin d'une rafale de frappe. */
const DEBOUNCE_MS = 300;

export const LibrarySearch = memo(function LibrarySearch({ name, onSearch, onClose }: { name: string; onSearch: (text: string) => void; onClose: () => void }) {
  const { t } = useTranslation(["common", "search"]);
  const [text, setText] = useState("");
  const tell = useRef(onSearch);
  useEffect(() => { tell.current = onSearch; }, [onSearch]);
  useEffect(() => {
    const timer = setTimeout(() => tell.current(text.trim()), text === "" ? 0 : DEBOUNCE_MS);
    return () => clearTimeout(timer);
  }, [text]);
  return (
    <View style={st.row}>
      <FieldPlate style={st.field}>
        <SearchField
          autoFocus value={text} onChange={setText} placeholder={t("common:searchInLibrary", { name })} clearLabel={t("search:clear")}
          returnKeyType="search" autoCorrect={false}
        />
      </FieldPlate>
      <RoundButton size={44} icon="x-bold" label={t("search:close")} onPress={onClose} />
    </View>
  );
});

const st = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center", gap: 10, marginBottom: 18 },
  field: { flex: 1 },
});
