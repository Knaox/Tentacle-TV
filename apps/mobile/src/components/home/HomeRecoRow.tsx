import { useCallback, useEffect } from "react";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { DiscoveryRecoPageView } from "@tentacle-tv/core/generated/DiscoveryRecoPageView";
import { useGoToRoot } from "@/kit/shell";
import { RecoShelf } from "@/components/reco/RecoShelf";
import { RecoFilterChip } from "@/components/reco/filters/RecoFilterChip";
import { RECO_PAGE } from "@/components/reco/recoPage";
import { useDismissReco } from "@/components/reco/useDismissReco";
import type { HomeRowProps } from "./HomeRow";

/** Une rangée de « Pour vous » sur l'accueil, lue dans LA page des recommandations. Rien d'elle dans la page : pas de place vide. */
export function HomeRecoRow({ row, density, chip, onEmpty }: HomeRowProps) {
  const { t } = useTranslation();
  const go = useGoToRoot();
  const dismiss = useDismissReco();
  const { recoRow } = row;
  const { status, data } = useCoreQuery(RECO_PAGE, {
    select: useCallback((view: DiscoveryRecoPageView) => view.rows.find(({ key }) => key === recoRow) ?? null, [recoRow]),
  });
  const empty = !data || data.items.length === 0;
  useEffect(() => { if (status !== "loading") onEmpty(row.key, empty); }, [status, empty, onEmpty, row.key]);
  const more = useCallback(() => go("/for-you"), [go]);
  if (empty) return null;
  return <RecoShelf row={data} density={density} onDismiss={dismiss} more={t("common:seeAll")} onMore={more} chip={chip ? <RecoFilterChip /> : undefined} />;
}
