import { Fragment, useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { StyleSheet, View, type LayoutChangeEvent } from "react-native";
import type { OpenCardMetrics } from "@tentacle-tv/tv-core";
import { NATIVE_RING } from "../../redesign/focus/nativeRing";
import { RowTopProvider } from "../../redesign/openRow/OpenRowSection";
import { PageRows } from "../../redesign/openRow/PageRows";
import { useSectionRanks } from "../../redesign/openRow/pageSections";
import { usePageSlots } from "../../redesign/rows/usePageSlots";

/**
 * Les rangées d'une bibliothèque ou d'une liste. Android TV : sept au plus, qui se
 * RECYCLENT (tv-core `cards/pageSlots`) — celle qui s'éloigne au-dessus redevient
 * celle qui va paraître en dessous, avec ses vues : une flèche tenue n'en crée
 * aucune. Les autres gardent leur place, vide ; leurs titres restent dans le cache
 * des requêtes. Apple TV : toutes, comme avant.
 *
 * Une rangée rendue ici change donc de GROUPE en vivant : rien de ce qu'elle retient
 * d'un rendu à l'autre ne doit parler du groupe d'avant (`useOwnTitles`).
 */
interface GroupRowsProps<G extends { key: string }> {
  groups: readonly G[];
  metrics: OpenCardMetrics;
  render: (group: G, rank: number) => ReactNode;
  /** Une rangée peut se révéler vide (un filtre que le serveur ne sait pas appliquer) : elle ne prend alors aucune
   *  place, ce que des rangées posées d'avance ne savent pas faire — elles se montent et se démontent (`PageRows`). */
  mayVanish?: boolean;
}

export function GroupRowsWindow<G extends { key: string }>(props: GroupRowsProps<G>) {
  const { rowHeight } = props.metrics;
  const heightOf = useCallback(() => rowHeight, [rowHeight]);
  if (NATIVE_RING && props.mayVanish) return <PageRows rows={props.groups} firstRank={0} limit={props.groups.length} heightOf={heightOf} render={props.render} />;
  if (NATIVE_RING) return <RecycledRows {...props} />;
  return <>{props.groups.map((group, rank) => <Fragment key={group.key}>{props.render(group, rank)}</Fragment>)}</>;
}

function RecycledRows<G extends { key: string }>({ groups, metrics: { rowHeight }, render }: GroupRowsProps<G>) {
  const total = groups.length;
  const focus = useSectionRanks();
  const { ranks, follow } = usePageSlots(total);
  useEffect(() => focus?.(follow), [focus, follow]);
  /** Où commence la première rangée dans la page, sous son en-tête. */
  const [origin, setOrigin] = useState<number | null>(null);
  const onLayout = useCallback((event: LayoutChangeEvent) => setOrigin(event.nativeEvent.layout.y), []);
  return (
    <View onLayout={onLayout} style={{ height: total * rowHeight }}>
      {ranks.map((at, slot) => (at === null ? null : (
        <View key={slot} collapsable={false} style={[styles.row, { top: at * rowHeight }]}>
          <RowTopProvider value={origin === null ? null : origin + at * rowHeight}>{render(groups[at], at)}</RowTopProvider>
        </View>
      )))}
    </View>
  );
}

const styles = StyleSheet.create({ row: { position: "absolute", left: 0, right: 0 } });

/**
 * Ce qu'une requête rend pour CETTE rangée : pendant qu'elle charge un autre groupe,
 * elle rend encore les titres de celui d'avant (`keepPreviousData`, voulu quand un
 * filtre change). `stale` : ce qu'elle rend est d'avant.
 */
export function useOwnTitles<T>(key: string, data: T | undefined, stale: boolean): T | undefined {
  const owner = useRef<string | null>(null);
  if (data !== undefined && !stale) owner.current = key;
  return owner.current === key ? data : undefined;
}
