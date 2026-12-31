import { memo, useCallback, useEffect, useState } from "react";
import { ScrollView, StyleSheet, Text, View } from "react-native";
import { requestRowKey } from "@tentacle-tv/tv-core";
import { TV_MOTION, TV_STAGE } from "@tentacle-tv/theme";
import { PillButton } from "../../controls/PillButton";
import { useForcedFocusKey } from "../../focus/focusPreview";
import { PageBody } from "../../motion/PageBody";
import { NavRail, type NavRailProps } from "../../nav/NavRail";
import { ArrivalPoster } from "../../requests/ArrivalPoster";
import { RequestRow } from "../../requests/RequestRow";
import type { RequestItemModel } from "../../requests/requestTypes";
import { useLeavingItems } from "../../requests/useLeavingItems";
import { useSkin } from "../../skin/SkinProvider";
import { StatePage } from "../../state/StatePage";
import { text } from "../../theme/tokens";

/**
 * « Mes demandes » (« Mue TV », page 28) : à gauche, après la barre, le titre,
 * une phrase et la liste ; à droite, l'affiche de la demande visée, en grand,
 * qui reprend ses couleurs à mesure que le titre arrive (`ArrivalPoster`).
 *
 * Contrat — tout arrive résolu (`useMyRequests` → `requestItemModel`) :
 * - `items` : `null` tant que la liste se lit ; vide : la page d'état et sa
 *   sortie (`onEmptyAction`) — jamais une page sans rien de focalisable ;
 * - une demande qui disparaît des données en avançant est ARRIVÉE : toute sa
 *   couleur, « Disponible », puis elle sort en douceur (`useLeavingItems`) ;
 * - `onPressRow` : ce que dit OK (l'intégration en fait un avis bref).
 * Clés de focus : `requests:row:<clé>`, `empty:primary`.
 */
export interface RequestsViewProps {
  nav: NavRailProps;
  title: string;
  /** « L’affiche reprend ses couleurs à mesure que le titre arrive. » */
  note: string;
  items: RequestItemModel[] | null;
  loadingText: string;
  empty: { message: string; actionLabel: string };
  onEmptyAction?: () => void;
  onPressRow?: (key: string) => void;
  /** Les lignes encore là, dans leur ordre : une demande arrivée y reste le temps de se montrer, une demande qui sort n'y est plus. */
  onShownKeys?: (keys: string[]) => void;
}

/** Les cotes de l'artefact (`.arr`, `.body`). */
const POSTER = { right: 150, top: 110, width: 573, height: 860, radius: 34 } as const;
/** Un point au-dessus de l'artefact : iOS pose ces lignes un point plus bas. */
const TOP = 149;
const COLUMN = 1920 - TV_STAGE.contentLeft - 900;
/** Du haut de la liste au bas de l'écran : le titre, la phrase et leurs écarts au-dessus. */
const LIST_HEIGHT = 1080 - 342;

/** Une demande qui part s'efface en ce temps, puis s'en va : les suivantes remontent aussitôt. */
const LEAVING_MS = TV_MOTION.overlay.veilOutMs + 60;
/** Une demande ARRIVÉE se montre ainsi — sa couleur, « Disponible » — avant de partir. */
const ARRIVED_MS = 1400;

export const RequestsView = memo(function RequestsView({ nav, title, note, items, loadingText, empty, onEmptyAction, onPressRow, onShownKeys }: RequestsViewProps) {
  const { bg, ink, ink2 } = useSkin();
  const rows = useLeavingItems(items, { leavingMs: LEAVING_MS, arrivedMs: ARRIVED_MS });
  const signature = items === null ? null : rows.filter((row) => !row.leaving).map((row) => row.item.key).join("|");
  useEffect(() => {
    if (signature !== null) onShownKeys?.(signature ? signature.split("|") : []);
  }, [signature, onShownKeys]);
  const [focusedKey, setFocusedKey] = useState<string | null>(null);
  const onFocused = useCallback((key: string) => setFocusedKey(key), []);
  // Le focus figé du banc ne passe pas par `onFocused` : il désigne sa ligne par sa clé.
  const forced = useForcedFocusKey();
  const isShown = (key: string) => (forced ? requestRowKey(key) === forced : key === focusedKey);
  const shown = (rows.find((row) => isShown(row.item.key)) ?? rows[0])?.item;
  return (
    <View style={[styles.root, { backgroundColor: bg }]}>
      {/* L'affiche est au fond de la page : la barre qui s'ouvre pousse la liste, pas elle. */}
      {shown ? (
        <View pointerEvents="none" style={styles.poster}>
          <ArrivalPoster key={shown.key} uri={shown.posterUri} title={shown.title} width={POSTER.width} height={POSTER.height} radius={POSTER.radius} arrival={shown.arrival} />
        </View>
      ) : null}
      <PageBody pushed={nav.expanded}>
        {items !== null && rows.length === 0 ? (
          <StatePage title={title} note={empty.message}>
            <PillButton label={empty.actionLabel} focusKey="empty:primary" onPress={onEmptyAction} />
          </StatePage>
        ) : (
          <View style={styles.column}>
            <Text style={[text.d1, { color: ink }]} numberOfLines={1} accessibilityRole="header">{title}</Text>
            <Text style={[styles.note, { color: ink2 }]} numberOfLines={1}>{items === null ? loadingText : note}</Text>
            <ScrollView style={styles.list} contentContainerStyle={styles.rows} showsVerticalScrollIndicator={false}>
              {rows.map((row, index) => (
                <RequestRow key={row.item.key} item={row.item} index={index} leaving={row.leaving} fresh={row.fresh} onFocused={onFocused} onPress={onPressRow} />
              ))}
            </ScrollView>
          </View>
        )}
      </PageBody>
      <NavRail {...nav} />
    </View>
  );
});

const styles = StyleSheet.create({
  root: { flex: 1 },
  poster: { position: "absolute", right: POSTER.right, top: POSTER.top, width: POSTER.width, height: POSTER.height },
  column: { position: "absolute", left: TV_STAGE.contentLeft, top: TOP, width: COLUMN },
  note: { ...text.body, marginTop: 13 },
  list: { maxHeight: LIST_HEIGHT, marginTop: 35.1 },
  rows: { paddingBottom: 150 },
});
