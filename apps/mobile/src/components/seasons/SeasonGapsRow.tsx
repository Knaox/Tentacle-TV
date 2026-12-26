import { memo } from "react";
import { useTranslation } from "react-i18next";
import { useCoreFeature, useCoreQuery } from "@tentacle-tv/api-client";
import type { TitleSheetView } from "@tentacle-tv/core/generated/TitleSheetView";
import { OptionRow } from "@/kit";

interface SeasonGapsRowProps {
  view: Pick<TitleSheetView, "rating">;
  /** La clé de la série dont on veut choisir les saisons : la feuille change de contenu, sans se refermer. */
  onPick: (key: string) => void;
}

/** « 2 saisons à demander » : la ligne d'une série incomplète, là où une extension sait la compléter. Sinon, rien. */
export const SeasonGapsRow = memo(function SeasonGapsRow({ view, onPick }: SeasonGapsRowProps) {
  const { t, i18n } = useTranslation("requests");
  const known = useCoreFeature("extensions.titles");
  const tmdb = view.rating?.identity.tmdbId;
  const key = known && tmdb ? `tv:${tmdb}` : null;
  const gaps = useCoreQuery(key ? { domain: "extensions", type: "titleGaps", keys: [key], lang: i18n.language.slice(0, 2) } : null);
  const count = key ? (gaps.data?.[key]?.filter((season) => season.requestable).length ?? 0) : 0;
  if (!key || count === 0) return null;
  return <OptionRow title={t("missingSeasons", { count })} icon="plus-bold" onPress={() => onPick(key)} />;
});
