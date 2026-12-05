/**
 * Octave mobile — la page d'une liste de titres (playlist, « Titres likés ») : la tête de page, la barre de
 * la liste (chercher, trier, filtrer), les titres, et ses états (attente à la place des rangées, vide, « aucun
 * titre ne correspond »). La barre du haut garde le retour (verre) et, à droite, « Modifier » puis les actions
 * de la page. L'ordre ne se change QU'EN MODE « MODIFIER » (poignées, et « – » sur une playlist modifiable) :
 * hors de ce mode, aucune poignée, et la rangée se balaie (« Lire ensuite », file). « Modifier » est aussi la
 * SÉLECTION (ajout du 29/10) : une case par rangée, toucher coche, et la barre des gestes groupés (modèle partagé,
 * comme le bureau) — « Retirer » y remplace le « – » des rangées. Les feuilles et avis des pages (m3) sont montés
 * ici comme sur toute page d'Octave.
 */

import { useEffect, useMemo, useState, type ReactElement, type ReactNode } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useSharedValue, type SharedValue } from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import { SearchX } from "lucide-react-native";
import type { useListOrder } from "@tentacle-tv/api-client";
import type { MusicEnrichSuggestion } from "@tentacle-tv/shared/music";
import { enrichListRows, type ListRow } from "@tentacle-tv/shared/octave";
import { typography, useTheme } from "@/theme";
import { OctavePagesHost } from "../../pages";
import { PageTopBar } from "../../pages/entity/PageTopBar";
import { EmptyState, PillButton, TrackRowsSkeleton } from "../../pages/ui/ViewStates";
import { usePageMetrics } from "../../pages/ui/pageStyle";
import { ListControls } from "../controls/ListControls";
import { ReorderableTrackList } from "../reorder/ReorderableTrackList";
import type { QueueShape } from "../../pages/env/playFrom";
import { GlassTextButton } from "./BarButtons";
import { MobileSelectionBar } from "../../pages/selection/MobileSelectionBar";
import { SELECTION_BAR_ROOM, selectionBarBottom, useTrackSelection } from "../../pages/selection/useTrackSelection";

type ListOrder = ReturnType<typeof useListOrder>;

interface Props {
  title: string;
  contextId: string;
  /** La tête de page, qui reçoit le défilement (image qui grandit, s'efface). */
  hero: (scrollY: SharedValue<number>) => ReactElement;
  natural: readonly ListRow[];
  order: ListOrder;
  loading: boolean;
  /** L'état vide (aucun titre du tout). */
  empty: ReactElement;
  /** Le « – » de chaque rangée en mode « Modifier » (playlist modifiable seulement). */
  onRemove?: (row: ListRow) => void;
  /** « Retirer » de la barre de sélection (playlist modifiable) : les rangées cochées, d'un geste. */
  onRemoveRows?: (rowKeys: readonly string[]) => void;
  /** À droite de la barre du haut, après « Modifier ». */
  actions?: ReactNode;
  /** « Enrichir » (M-18) : les suggestions intercalées hors du mode « Modifier », et leurs gestes. */
  suggestions?: readonly MusicEnrichSuggestion[];
  suggestionActions?: (row: ListRow) => ReactNode;
  /** Sous les titres, à part (S1205 : « Suggestions pour la suite ») ; jamais en mode « Modifier ». */
  footer?: (scrollY: SharedValue<number>) => ReactElement | null;
  /** La file retouchée quand une rangée lance la liste. */
  shape?: QueueShape;
}

export function ListPage({ title, contextId, hero, natural, order, loading, empty, onRemove, onRemoveRows, actions, suggestions, suggestionActions, footer, shape }: Props) {
  const { t } = useTranslation("music");
  const { t: tl } = useTranslation("musicLists");
  const theme = useTheme();
  const insets = useSafeAreaInsets();
  const { gutter, bottomInset } = usePageMetrics();
  const scrollY = useSharedValue(0);
  const block = order.reorder?.block ?? null;
  // « Modifier » existe dès qu'il y a quelque chose à modifier : l'ordre (liste du compte) ou les titres.
  // (et la sélection : dès qu'il y a des titres, ajout du 29/10).
  const canEdit = !loading && natural.length > 0;
  const [editRequested, setEditing] = useState(false);
  const editing = canEdit && editRequested;
  // Enrichie : les suggestions à leur place, mais jamais en mode « Modifier » (ni glissées, ni cochées, ni retirées).
  const rows = useMemo(
    () => (editing || !suggestions || suggestions.length === 0 ? order.rows : enrichListRows(order.rows, suggestions)),
    [editing, order.rows, suggestions],
  );
  // « Modifier » ouvre la sélection (vide) ; « OK » la ferme.
  const keys = useMemo(() => rows.map((r) => r.rowKey), [rows]);
  const selection = useTrackSelection(keys);
  const { start, clear } = selection;
  useEffect(() => {
    if (editing) start();
    else clear();
  }, [clear, editing, start]);
  const chosenTracks = useMemo(() => {
    const byKey = new Map(rows.map((r) => [r.rowKey, r.track]));
    return selection.chosen.flatMap((k) => byKey.get(k) ?? []);
  }, [rows, selection.chosen]);
  // Ordre bloqué (recherche, filtre, tri) : pas de poignée, la barre dit seule pourquoi.
  const editHint = editing && block === null && order.reorder !== null ? tl(onRemove ? "editHint" : "reorderHint") : null;

  const header = (
    <View>
      {hero(scrollY)}
      {!loading && natural.length > 0 && order.capable ? (
        <ListControls
          gutter={gutter}
          query={order.query}
          onQuery={order.setQuery}
          filter={order.filter}
          filters={order.filters}
          onFilter={order.setFilter}
          prefs={order.prefs}
          sorts={order.sorts}
          onSort={order.onSort}
          shown={order.rows.length}
          total={natural.length}
          block={block}
        />
      ) : null}
      {editHint ? <Text style={[typography.small, styles.hint, { color: theme.colors.text.tertiary, paddingHorizontal: gutter }]}>{editHint}</Text> : null}
      {loading ? <TrackRowsSkeleton count={10} gutter={gutter} /> : null}
      {!loading && natural.length === 0 ? empty : null}
      {!loading && natural.length > 0 && order.rows.length === 0 ? (
        <EmptyState icon={SearchX} title={t("listOrder.noMatch")} hint={t("listOrder.noMatchHint")} action={<PillButton label={t("listOrder.reset")} onPress={order.reset} />} />
      ) : null}
    </View>
  );

  return (
    <View style={styles.page}>
      <ReorderableTrackList
        rows={loading ? [] : rows}
        contextId={contextId}
        gutter={gutter}
        scrollY={scrollY}
        header={header}
        bottomInset={bottomInset}
        reorder={order.reorder}
        editing={editing}
        onRemove={editing ? onRemove : undefined}
        selected={editing ? selection.selected : undefined}
        onToggle={editing ? selection.toggle : undefined}
        extraBottom={editing ? SELECTION_BAR_ROOM : 0}
        onSwipeRemove={editing ? undefined : onRemove}
        suggestionActions={suggestionActions}
        footer={footer && !editing && !loading && natural.length > 0 ? footer(scrollY) : null}
        shape={shape}
      />
      <PageTopBar title={title} scrollY={scrollY} threshold={320} />
      {canEdit || actions ? (
        <View style={[styles.actions, { top: insets.top + 4, right: gutter - 4 }]}>
          {canEdit ? <GlassTextButton label={editing ? tl("done") : tl("edit")} strong={editing} onPress={() => setEditing(!editing)} /> : null}
          {actions}
        </View>
      ) : null}
      {editing ? (
        <MobileSelectionBar
          count={chosenTracks.length}
          total={rows.length}
          tracks={chosenTracks}
          bottom={selectionBarBottom(bottomInset)}
          onSelectAll={selection.selectAll}
          onDone={() => setEditing(false)}
          onRemove={onRemoveRows ? () => onRemoveRows(selection.chosen) : undefined}
        />
      ) : null}
      <OctavePagesHost />
    </View>
  );
}

const styles = StyleSheet.create({
  page: { flex: 1 },
  hint: { paddingBottom: 8 },
  actions: { position: "absolute", zIndex: 11, flexDirection: "row", alignItems: "center", gap: 8 },
});
