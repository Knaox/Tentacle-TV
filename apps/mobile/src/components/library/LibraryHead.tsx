/** La tête d'une bibliothèque : les bibliothèques en puces, son nom en géant, ses nombres, ses outils. */
import { memo, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { WallFacts } from "@tentacle-tv/core/generated/WallFacts";
import { Button, Chips, GiantTitle, RoundButton, Txt, useKitSize } from "@/kit";
import type { Browse } from "@/components/filters/useBrowse";
import { useCounts } from "@/hooks/useCounts";

export interface LibraryChoice {
  id: string;
  name: string;
}

interface LibraryHeadProps {
  library: LibraryChoice;
  /** L'onglet passe d'une bibliothèque à l'autre ; une bibliothèque ouverte d'ailleurs est seule. */
  libraries?: readonly LibraryChoice[];
  onPick?: (id: string) => void;
  facts: WallFacts | null;
  /** « 20 h 18 » : la durée de tous ses films. */
  time: string | null;
  /** Un filtre est posé : on dit ce qu'il laisse, pas ce que la bibliothèque compte. */
  narrowed: boolean;
  total: number | null;
  browse: Browse;
  /** `false` : la série en cours tient la place du tri au hasard. */
  onRandom: () => void;
  drawing: boolean;
  onFilters: () => void;
  onSearch: () => void;
}

export const LibraryHead = memo(function LibraryHead({
  library, libraries, onPick, facts, time, narrowed, total, browse, onRandom, drawing, onFilters, onSearch,
}: LibraryHeadProps) {
  const { t } = useTranslation(["library", "mue", "common"]);
  const { counted } = useCounts();
  const { pad } = useKitSize();
  const options = useMemo(() => (libraries ?? []).map(({ id, name }) => ({ key: id, label: name })), [libraries]);
  const line = useMemo(() => {
    if (narrowed || !facts) return total === null ? "" : t(narrowed ? "common:resultCount" : "library:titles", counted(total));
    return [
      t("library:titles", counted(facts.total)),
      facts.unwatched > 0 ? t("library:statUnwatched", counted(facts.unwatched)) : null,
      facts.resuming > 0 ? t("library:statInProgress", counted(facts.resuming)) : null,
      // « 50 h 00 » ne se coupe pas en bout de ligne.
      time ? t("mue:library.whole", { time: time.replace(/ /g, "\u00a0") }) : null,
    ].filter(Boolean).join(", ");
  }, [narrowed, facts, total, time, t, counted]);
  const { state, sorts } = browse;
  // Rien dans cette bibliothèque : la page le dit, il n'y a ni nombre à lire ni ordre à choisir.
  const bare = !narrowed && facts?.total === 0;
  const sort = sorts.find((one) => one.by === state?.sortBy);
  return (
    <View>
      {options.length > 1 && onPick ? <View style={st.kinds}><Chips options={options} value={library.id} onChange={onPick} label={t("common:librariesTitle")} /></View> : null}
      <GiantTitle size="film" max={pad ? 150 : 108}>{library.name}</GiantTitle>
      {/* La ligne garde sa place avant que ses nombres arrivent : rien ne descend. */}
      <Txt tone="ink2" num style={st.count}>{(bare ? "" : line) || " "}</Txt>
      {bare ? null : <View style={st.tools}>
        <Button size="small" icon="shuffle-regular" busy={drawing} onPress={onRandom}>{t("mue:library.random")}</Button>
        <View style={st.grow} />
        <Button
          size="small" icon={state?.sortBy === "Color" ? "palette-fill" : "sliders_horizontal-regular"} onPress={onFilters}
          label={sort ? t("library:sortedBy", { sort: t(sort.label) }) : t("common:sortAndFilter")}
        >
          {sort ? t(sort.label) : t("common:sortBy")}
        </Button>
        <RoundButton size={36} icon="magnifying_glass-regular" label={t("common:searchInLibrary", { name: library.name })} onPress={onSearch} />
      </View>}
    </View>
  );
});

const st = StyleSheet.create({
  kinds: { marginBottom: 14 },
  count: { marginTop: 8 },
  tools: { flexDirection: "row", gap: 8, marginTop: 16, marginBottom: 18 },
  grow: { flex: 1 },
});
