/** Les séries trouvées à qui il manque des saisons : une question pour toute la page, et la feuille qui les demande. */
import { useCallback, useMemo, useState, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useCoreFeature, useCoreQuery } from "@tentacle-tv/api-client";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import { SeasonGapsSheet, type SeasonGapsTarget } from "@/components/seasons/SeasonGapsSheet";

export interface Gap {
  count: number;
  open: () => void;
}

export function useGaps(series: readonly TitleTile[]): { of: (tile: TitleTile | null | undefined) => Gap | null; sheet: ReactNode } {
  const { i18n } = useTranslation();
  const here = useCoreFeature("extensions.titles");
  const [target, setTarget] = useState<SeasonGapsTarget | null>(null);
  const keys = useMemo(() => [...new Set(series.flatMap((tile) => (tile.kind === "Series" && tile.titleKey ? [tile.titleKey] : [])))], [series]);
  const found = useCoreQuery(here && keys.length > 0 ? { domain: "extensions", type: "titleGaps", keys, lang: i18n.language.slice(0, 2) } : null);
  const gaps = found.data;
  const of = useCallback((tile: TitleTile | null | undefined): Gap | null => {
    const key = tile?.titleKey;
    const count = key ? (gaps?.[key]?.length ?? 0) : 0;
    return tile && key && count > 0 ? { count, open: () => setTarget({ seriesId: tile.id, key, name: tile.title, poster: tile.poster }) } : null;
  }, [gaps]);
  const close = useCallback(() => setTarget(null), []);
  return { of, sheet: here ? <SeasonGapsSheet target={target} onClose={close} /> : null };
}
