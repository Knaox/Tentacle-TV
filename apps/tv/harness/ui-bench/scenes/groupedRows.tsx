import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { MediaItem } from "@tentacle-tv/shared";
import { groupItems, type ItemRowMode } from "@tentacle-tv/tv-core";
import { useOpenCardMetrics } from "../../../src/redesign/openRow/OpenCardPage";
import { OpenRowSection } from "../../../src/redesign/openRow/OpenRowSection";
import { FIRST_ROW_REVEAL } from "../../../src/redesignWiring/groups/firstRow";
import { groupTitle } from "../../../src/redesignWiring/groups/groupTitle";
import { groupableOf } from "../../../src/redesignWiring/groups/ListGroupRows";
import type { BenchData } from "../data/benchData";
import { cardOf, yearOf } from "../data/models";

/**
 * Les rangées d'une page de catalogue au banc, comme l'app les monte
 * (`LibraryGroupRows`, `ListGroupRows`) : les vrais titres de l'instantané,
 * rangés par la règle commune. Les clés disent la PLACE de la rangée —
 * `group:0:2`, la troisième carte de la première — : une scène les connaît
 * sans savoir quel genre arrive en tête.
 */
export function GroupedRows({ data, items, mode, image }: {
  data: BenchData;
  items: readonly MediaItem[];
  mode: ItemRowMode;
  /** L'affiche d'un titre, quand l'instantané ne la connaît pas sous cet identifiant. */
  image?: (item: MediaItem) => string | undefined;
}) {
  const { t } = useTranslation();
  const metrics = useOpenCardMetrics();
  const groups = useMemo(() => {
    const byId = new Map(items.map((item) => [item.Id, item]));
    return groupItems(items.map(groupableOf), mode).map((group) => ({
      ...group,
      cards: group.ids.flatMap((id) => byId.get(id) ?? []).map((item) => (image ? { ...cardOf(data, item, yearOf(item)), posterUri: image(item) } : cardOf(data, item, yearOf(item)))),
    }));
  }, [data, items, mode, image]);
  return (
    <>
      {groups.map((group, rank) => (
        <OpenRowSection
          key={group.key}
          rowKey={`group:${rank}`}
          title={groupTitle(t, group.label)}
          count={group.cards.length}
          cards={group.cards}
          metrics={metrics}
          reveal={rank === 0 ? FIRST_ROW_REVEAL : undefined}
        />
      ))}
    </>
  );
}
