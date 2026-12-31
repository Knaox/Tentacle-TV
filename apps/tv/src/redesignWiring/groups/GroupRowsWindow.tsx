import { Fragment, useCallback, type ReactNode } from "react";
import type { OpenCardMetrics } from "@tentacle-tv/tv-core";
import { NATIVE_RING } from "../../redesign/focus/nativeRing";
import { PageRows } from "../../redesign/openRow/PageRows";

/**
 * Les rangées d'une bibliothèque ou d'une liste. Android TV : seules celles qui
 * sont près du focus existent (`PageRows`, comme l'Accueil) — une bibliothèque de
 * vingt genres gardait vingt rangées d'affiches montées, et une flèche tenue
 * traversait leurs vues à chaque image. Une rangée lointaine garde sa place ; ses
 * titres restent dans le cache des requêtes. Apple TV : toutes, comme avant.
 */
export function GroupRowsWindow<G extends { key: string }>({ groups, metrics, render }: {
  groups: readonly G[];
  metrics: OpenCardMetrics;
  render: (group: G, rank: number) => ReactNode;
}) {
  const { rowHeight } = metrics;
  const heightOf = useCallback(() => rowHeight, [rowHeight]);
  if (NATIVE_RING) return <PageRows rows={groups} firstRank={0} limit={groups.length} heightOf={heightOf} render={render} />;
  return <>{groups.map((group, rank) => <Fragment key={group.key}>{render(group, rank)}</Fragment>)}</>;
}
