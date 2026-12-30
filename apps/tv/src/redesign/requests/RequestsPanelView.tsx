import { memo, useCallback, useEffect, useState } from "react";
import { ScrollView, StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { TV_MOTION, TV_STAGE } from "@tentacle-tv/theme";
import { REQUESTS_VISIBLE_ROWS } from "@tentacle-tv/tv-core";
import { BACK_TOP, BackButton } from "../controls/BackButton";
import { useForcedFocusKey } from "../focus/focusPreview";
import { usePresence } from "../motion/useMotion";
import { SWAP_FLOOR } from "../motion/useSwap";
import { BRAND_SKIN } from "../skin/skin";
import { SkinProvider, useSkin } from "../skin/SkinProvider";
import { StatePage } from "../state/StatePage";
import { text } from "../theme/tokens";
import { ArrivalPoster } from "./ArrivalPoster";
import { RequestRow, requestRowKey, ROW_GAP, ROW_PITCH } from "./RequestRow";
import type { RequestItemModel } from "./requestTypes";
import { useLeavingItems } from "./useLeavingItems";

/**
 * « Mes demandes », en grand : à gauche, la croix Retour, le titre, le nombre,
 * puis la liste, en lecture seule (`RequestRow`) ; à droite, l'affiche d'une
 * demande qui reprend ses couleurs à mesure que le titre arrive
 * (`ArrivalPoster`) — celle de la ligne focalisée, sinon la première.
 *
 * Vue pure. Contrat :
 * - `items` : `null` tant qu'ils ne sont pas lus ; vide : la page d'état,
 *   « Vous n'avez rien en file d'attente. » et la mascotte ;
 * - une demande qui disparaît des données en avançant est ARRIVÉE : toute sa
 *   couleur, son camembert qui s'efface, « Disponible », puis elle sort en
 *   douceur (`useLeavingItems`) ; l'en-tête et l'affiche ne bougent pas ;
 * - `closing` joue la sortie, puis `onClosed` — c'est alors seulement que le
 *   câblage retire sa `Modal`.
 *
 * Focus (câblage) : la croix `requests:close`, seule action — elle prend
 * l'entrée ; les lignes `requests:row:<clé>` ne deviennent focalisables que
 * pour faire défiler une liste qui dépasse (`REQUESTS_VISIBLE_ROWS`, tv-core :
 * la liste en montre quatre et demie).
 */

export const REQUESTS_CLOSE_KEY = "requests:close";

const LEFT = TV_STAGE.contentLeft;
const COLUMN = 880;
const POSTER = { width: 573, height: 860, radius: 34, right: 150, top: 110 };
const LIST_MAX = ROW_PITCH * (REQUESTS_VISIBLE_ROWS + 0.5);
/** Ce que la page monte en arrivant. */
const RISE = 34;
/** Une demande qui part s'efface en ce temps, puis s'en va : les suivantes remontent aussitôt. */
const LEAVING_MS = TV_MOTION.overlay.veilOutMs + 60;
/** Une demande ARRIVÉE se montre ainsi — sa couleur, « Disponible » — avant de partir. */
const ARRIVED_MS = 1400;

export interface RequestsPanelViewProps {
  title: string;
  /** « 3 demandes » ; `null` : rien à compter. */
  subtitle: string | null;
  items: RequestItemModel[] | null;
  emptyText: string;
  loadingText: string;
  onClose?: () => void;
  closing?: boolean;
  onClosed?: () => void;
}

export const RequestsPanelView = memo(function RequestsPanelView(props: RequestsPanelViewProps) {
  return (
    <SkinProvider skin={BRAND_SKIN}>
      <Page {...props} />
    </SkinProvider>
  );
});

function Page({ title, subtitle, items, emptyText, loadingText, onClose, closing = false, onClosed }: RequestsPanelViewProps) {
  const { t } = useTranslation("requests");
  const { bg, ink, ink2, ink3 } = useSkin();
  const { rise, veil } = usePageMotion(closing, onClosed);
  const rows = useLeavingItems(items, { leavingMs: LEAVING_MS, arrivedMs: ARRIVED_MS });
  const [focusedKey, setFocusedKey] = useState<string | null>(null);
  const onFocused = useCallback((key: string) => setFocusedKey(key), []);
  // Le focus figé du banc ne passe pas par `onFocused` : il désigne sa ligne par sa clé.
  const forced = useForcedFocusKey();
  const isShown = (key: string) => (forced ? requestRowKey(key) === forced : key === focusedKey);
  const shown = (rows.find((row) => isShown(row.item.key)) ?? rows[0])?.item;
  const empty = items !== null && rows.length === 0;
  return (
    <View style={StyleSheet.absoluteFill}>
      <Animated.View pointerEvents="none" style={[StyleSheet.absoluteFill, { backgroundColor: bg }, veil]} />
      {/* `box-none`, jamais `none` : sur tvOS, un parent qui refuse les
          interactions rend ses enfants infocalisables. */}
      <Animated.View pointerEvents="box-none" style={[StyleSheet.absoluteFill, rise]}>
        {empty ? (
          <StatePage title={title} note={emptyText} />
        ) : (
          <>
            <View pointerEvents="none" style={styles.poster}>
              {shown ? (
                <ArrivalPoster key={shown.key} uri={shown.imageUri} width={POSTER.width} height={POSTER.height} radius={POSTER.radius} arrival={shown.arrival} />
              ) : null}
            </View>
            <View style={styles.column}>
              <View style={styles.heading}>
                <Text style={[text.d1, { color: ink }]} numberOfLines={1}>{title}</Text>
                {subtitle ? <Text style={[text.body, { color: ink3 }]} numberOfLines={1}>{subtitle}</Text> : null}
              </View>
              <Text style={[styles.note, { color: ink2 }]} numberOfLines={2}>{items === null ? loadingText : t("panelNote")}</Text>
              {rows.length > 0 ? (
                <ScrollView style={styles.list} contentContainerStyle={styles.rows} showsVerticalScrollIndicator={false}>
                  {rows.map((row, index) => (
                    <RequestRow key={row.item.key} item={row.item} index={index} leaving={row.leaving} fresh={row.fresh} onFocused={onFocused} />
                  ))}
                </ScrollView>
              ) : null}
            </View>
          </>
        )}
        {/* En dernier : rien ne recouvre la croix, et elle garde le focus quand la liste se vide. */}
        <View style={styles.back}>
          <BackButton focusKey={REQUESTS_CLOSE_KEY} onPress={onClose} />
        </View>
      </Animated.View>
    </View>
  );
}

/** La page monte sur le ressort `panel`, son fond en fondu ; la fin de la
 *  sortie du fond appelle `onClosed`. */
function usePageMotion(closing: boolean, onClosed?: () => void) {
  const page = usePresence(!closing, "panel");
  const veil = usePresence(!closing, "veil");
  useEffect(() => {
    if (!veil.mounted) onClosed?.();
  }, [veil.mounted, onClosed]);
  const p = page.progress;
  const v = veil.progress;
  return {
    // Jamais tout à fait 0 : tvOS tiendrait pour cachés ses focalisables (`SWAP_FLOOR`).
    rise: useAnimatedStyle(() => ({ opacity: Math.min(1, Math.max(SWAP_FLOOR, p.value)), transform: [{ translateY: RISE * (1 - p.value) }] })),
    veil: useAnimatedStyle(() => ({ opacity: v.value })),
  };
}

const styles = StyleSheet.create({
  poster: { position: "absolute", right: POSTER.right, top: POSTER.top, width: POSTER.width, height: POSTER.height },
  back: { position: "absolute", left: LEFT, top: BACK_TOP },
  // Sous la croix et son « Retour ».
  column: { position: "absolute", left: LEFT, top: 188, width: COLUMN },
  heading: { flexDirection: "row", alignItems: "baseline", gap: 28 },
  note: { ...text.body, marginTop: 14 },
  // Les lignes commencent sur la colonne du titre : leur blanc déborde à gauche.
  list: { maxHeight: LIST_MAX, marginTop: 26, marginLeft: -10 },
  rows: { gap: ROW_GAP },
});
