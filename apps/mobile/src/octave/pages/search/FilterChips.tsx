/** Octave mobile — ne garder qu'une sorte de résultats : titres, albums, artistes, playlists. */
import { memo } from "react";
import { useTranslation } from "react-i18next";
import type { SearchFilter } from "@tentacle-tv/shared/octave";
import { Chips } from "@/kit";

const FILTERS = [["all", "search.filterAll"], ["tracks", "search.tracks"], ["albums", "search.albums"], ["artists", "search.artists"], ["playlists", "search.playlists"]] as const satisfies readonly (readonly [SearchFilter, string])[];

export const FilterChips = memo(function FilterChips({ value, onChange }: { value: SearchFilter; onChange: (filter: SearchFilter) => void }) {
  const { t } = useTranslation("music");
  return <Chips<SearchFilter> options={FILTERS.map(([key, name]) => ({ key, label: t(name) }))} value={value} onChange={onChange} label={t("search.filters")} />;
});
