import { useMemo } from "react";
import { useLocalSearchParams } from "expo-router";

import { useTheme } from "@/theme/appThemeContext";
import { Gallery, type GalleryState } from "./Gallery";
import { PAGE_KEYS } from "./pages";
import { BAR_CASES } from "./ShellPreview";
import { PASSAGES, type Passage } from "./passages/Passage";

const PASSAGE_KEYS = Object.keys(PASSAGES) as Passage[];

/** La route `/dev/kit` : la page, la peau et le mode se disent dans l'adresse. */
export function GalleryScreen() {
  const params = useLocalSearchParams<{ page?: string; skin?: string; mode?: string; bare?: string; film?: string; passage?: string; chrome?: string; bar?: string }>();
  const theme = useTheme();
  const initial = useMemo<GalleryState>(() => ({
    page: PAGE_KEYS.find((key) => key === params.page) ?? "pieces",
    skin: params.skin ?? "ink",
    mode: params.mode === "light" || params.mode === "dark" ? params.mode : theme.scheme,
    bare: params.bare === "1",
    film: params.film,
    chrome: params.chrome === "1",
    bar: BAR_CASES.find((key) => key === params.bar),
    passage: PASSAGE_KEYS.find((key) => key === params.passage),
  // L'adresse donne le départ ; ensuite, ce sont les boutons.
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }), []);
  return <Gallery initial={initial} />;
}
