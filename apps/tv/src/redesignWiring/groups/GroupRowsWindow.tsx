import { Fragment, useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { StyleSheet, View, type LayoutChangeEvent } from "react-native";
import { PAGE_SLOT_COUNT, pageSlotsAt, rankOfSlot, type OpenCardMetrics } from "@tentacle-tv/tv-core";
import { NATIVE_RING } from "../../redesign/focus/nativeRing";
import { RowTopProvider } from "../../redesign/openRow/OpenRowSection";
import { PageRows } from "../../redesign/openRow/PageRows";
import { useSectionRanks } from "../../redesign/openRow/pageSections";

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
  const ranks = useSectionRanks();
  const rank = useRef(-1);
  const [followed, setSlots] = useState(() => pageSlotsAt(null, -1, total));
  useEffect(
    () => ranks?.((next) => {
      rank.current = next;
      setSlots((before) => pageSlotsAt(before, next, total));
    }),
    [ranks, total],
  );
  // La liste a raccourci ou grandi (un filtre, un autre rangement) : la fenêtre suit, sans attendre le focus.
  const { start, end } = pageSlotsAt(followed, Math.min(rank.current, total - 1), total);
  /** Où commence la première rangée dans la page, sous son en-tête. */
  const [origin, setOrigin] = useState<number | null>(null);
  const onLayout = useCallback((event: LayoutChangeEvent) => setOrigin(event.nativeEvent.layout.y), []);
  // Toujours dans l'ordre des PLACES, jamais dans celui des rangs : React déplacerait les vues de l'une à l'autre,
  // et la rangée focalisée, retirée puis remise, perdrait le focus. Seule la hauteur où chacune se pose change.
  return (
    <View onLayout={onLayout} style={{ height: total * rowHeight }}>
      {Array.from({ length: Math.min(PAGE_SLOT_COUNT, total) }, (_, slot) => {
        const at = rankOfSlot(slot, start);
        if (at >= end) return null;
        return (
          <View key={slot} collapsable={false} style={[styles.row, { top: at * rowHeight }]}>
            <RowTopProvider value={origin === null ? null : origin + at * rowHeight}>{render(groups[at], at)}</RowTopProvider>
          </View>
        );
      })}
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
