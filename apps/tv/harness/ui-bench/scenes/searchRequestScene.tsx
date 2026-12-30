import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { SearchResponse } from "@tentacle-tv/shared";
import type { CardModel } from "../../../src/redesign/cards/cardTypes";
import { SearchView } from "../../../src/redesign/screens/search/SearchView";
import type { BenchData } from "../data/benchData";
import { navOf } from "../data/screenModels";
import { inputLabels, resultsOf, sectionsOf } from "../data/searchModels";

/** Une recherche avec sa rangée « À demander », par le modèle de l'écran (`searchSections`). */
export function SearchRequestScene({ data, query, response, absent }: {
  data: BenchData;
  query: string;
  response: SearchResponse;
  absent: CardModel[];
}) {
  const { i18n: live } = useTranslation();
  const sections = useMemo(() => sectionsOf(data, response, { absent }), [data, response, absent, live.language]); // eslint-disable-line react-hooks/exhaustive-deps
  return <SearchView nav={navOf(data, "Search")} query={query} content={resultsOf(sections)} labels={inputLabels()} dictation="system" onLongPressCard={() => undefined} />;
}
