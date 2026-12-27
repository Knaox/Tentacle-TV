/**
 * Octave mobile — la page d'une liste de titres (playlist, « Titres likés ») : la tête, de quoi chercher et trier, les titres, et ses
 * états. L'ordre ne se change QU'EN MODE « MODIFIER » (le crayon de l'en-tête) : des poignées, une case par rangée, et la barre des
 * gestes groupés, comme au bureau. Hors de ce mode, une rangée se balaie.
 */
import { useCallback, useEffect, useMemo, useRef, useState, type ReactElement, type ReactNode } from "react";
import { View } from "react-native";
import { runOnUI, scrollTo } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { useListOrder } from "@tentacle-tv/api-client";
import type { MusicEnrichSuggestion } from "@tentacle-tv/shared/music";
import { enrichListRows, type ListRow } from "@tentacle-tv/shared/octave";
import { Button, Txt, useKitSize, type SkinFace } from "@/kit";
import { PageHead, type HeadAction } from "@/kit/shell";
import { useOctavePageScroll, type OctavePageScroll } from "../../layout/useOctavePageScroll";
import { HEAD_FROM } from "../../pages/entity/TrackCollectionPage";
import { MobileSelectionBar } from "../../pages/selection/MobileSelectionBar";
import { SELECTION_BAR_ROOM, useTrackSelection } from "../../pages/selection/useTrackSelection";
import { MusicPage, usePageRoom } from "../../pages/ui/MusicPage";
import { TRACK_ROW_HEIGHT } from "../../pages/ui/rowSize";
import { EmptyState, TrackRowsSkeleton } from "../../pages/ui/ViewStates";
import { ListControls } from "../controls/ListControls";
import { ReorderableTrackList } from "../reorder/ReorderableTrackList";

type ListOrder = ReturnType<typeof useListOrder>;

interface Props {
  title: string;
  contextId: string;
  face?: SkinFace;
  /** La tête de page ; elle suit le défilement. */
  head: (page: OctavePageScroll) => ReactElement;
  natural: readonly ListRow[];
  order: ListOrder;
  loading: boolean;
  /** L'état vide (aucun titre du tout). */
  empty: ReactElement;
  /** Glissée hors de la liste, ou « Retirer » de la barre de sélection : là où le compte le peut. */
  onRemove?: (rowKeys: readonly string[]) => void;
  /** « Enrichir » : les suggestions intercalées hors du mode « Modifier », et leurs gestes. */
  suggestions?: readonly MusicEnrichSuggestion[];
  suggestionActions?: (row: ListRow) => ReactNode;
  /** Sous les titres, à part (« Suggestions pour la suite ») ; jamais en mode « Modifier ». */
  footer?: (page: OctavePageScroll) => ReactElement | null;
}

export function ListPage({ title, contextId, face, head, natural, order, loading, empty, onRemove, suggestions, suggestionActions, footer }: Props) {
  const { t } = useTranslation("music");
  const { t: tl } = useTranslation("musicLists");
  const page = useOctavePageScroll();
  const some = !loading && natural.length > 0;
  const [asked, setEditing] = useState(false);
  const editing = some && asked;
  // Enrichie : les suggestions à leur place, mais jamais en mode « Modifier » (ni glissées, ni cochées, ni retirées).
  const rows = useMemo(() => (editing || !suggestions?.length ? order.rows : enrichListRows(order.rows, suggestions)), [editing, order.rows, suggestions]);
  const selection = useTrackSelection(useMemo(() => rows.map((row) => row.rowKey), [rows]));
  const { start, clear, selected } = selection;
  useEffect(() => { if (editing) start(); else clear(); }, [clear, editing, start]);
  const chosen = useMemo(() => rows.flatMap((row) => (selected.has(row.rowKey) ? [row.track] : [])), [rows, selected]);
  const removeOne = useCallback((row: ListRow) => onRemove?.([row.rowKey]), [onRemove]);
  const block = order.reorder?.block ?? null;
  // Un ordre bloqué (recherche, filtre) se dit déjà dans la barre de la liste.
  const hint = editing && block === null && order.reorder !== null ? tl(onRemove ? "editHint" : "reorderHint") : null;
  const { height } = useKitSize();
  const room = usePageRoom(false);
  const tall = useRef({ head: 0, above: 0 });
  /** Ranger, c'est voir ses titres : la tête passe sous l'en-tête, sans aller plus bas que la fin de la liste. */
  const edit = () => {
    setEditing(true);
    const end = room.paddingTop + tall.current.above + rows.length * TRACK_ROW_HEIGHT + room.paddingBottom + SELECTION_BAR_ROOM - height;
    const y = Math.min(tall.current.head, end);
    if (page.scrollY.value < y) runOnUI(() => { "worklet"; scrollTo(page.ref, 0, y, true); })();
  };
  const actions: HeadAction[] = !some ? [] : [
    editing ? { key: "done", icon: "check-bold", label: tl("done"), onPress: () => setEditing(false) } : { key: "edit", icon: "pencil_simple-regular", label: tl("edit"), onPress: edit },
  ];

  const header = (
    <View onLayout={(event) => { tall.current.above = event.nativeEvent.layout.height; }}>
      <View onLayout={(event) => { tall.current.head = event.nativeEvent.layout.height; }}>{head(page)}</View>
      {some && order.capable ? (
        <ListControls
          query={order.query} onQuery={order.setQuery} filter={order.filter} filters={order.filters} onFilter={order.setFilter}
          prefs={order.prefs} sorts={order.sorts} onSort={order.onSort} shown={order.rows.length} total={natural.length} block={block}
        />
      ) : null}
      {hint ? <Txt kind="note" tone="ink3" style={HINT}>{hint}</Txt> : null}
      {loading ? <TrackRowsSkeleton count={10} /> : natural.length === 0 ? empty : order.rows.length === 0 ? (
        <EmptyState icon="magnifying_glass_minus-regular" title={t("listOrder.noMatch")} hint={t("listOrder.noMatchHint")} action={<Button onPress={order.reset}>{t("listOrder.reset")}</Button>} />
      ) : null}
    </View>
  );
  return (
    <MusicPage face={face}>
      <ReorderableTrackList
        page={page} rows={loading ? NO_ROWS : rows} contextId={contextId} header={header} footer={some && !editing ? footer?.(page) : null}
        reorder={order.reorder} editing={editing} selected={selected} onToggle={selection.toggle}
        onRemove={onRemove && !editing ? removeOne : undefined} suggestionActions={suggestionActions}
      />
      <PageHead title={title} scrollY={page.scrollY} from={HEAD_FROM} actions={actions} />
      {editing ? (
        <MobileSelectionBar
          count={chosen.length} total={rows.length} tracks={chosen} onSelectAll={selection.selectAll} onDone={() => setEditing(false)}
          onRemove={onRemove ? () => onRemove(selection.chosen) : undefined}
        />
      ) : null}
    </MusicPage>
  );
}

const NO_ROWS: readonly ListRow[] = [];
const HINT = { marginBottom: 8 } as const;
