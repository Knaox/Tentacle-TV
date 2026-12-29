/**
 * Octave mobile — la barre d'une sélection, un verre posé au-dessus des onglets et du mini-lecteur : combien de titres, « Tout
 * sélectionner », puis les gestes que le moteur offre (`useSelectionActions`, le même modèle que le bureau). Une icône et son mot
 * par geste, sous le pouce. Un geste fait, la sélection se ferme.
 */
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { FLOAT_SHADOW, Glass, Icon, Press, TextLink, Txt, useGutters, useSkin, type IconName } from "@/kit";
import { haptic } from "@/utils/haptics";
import { openPlaylistChooser } from "../../gestures/chooserStore";
import { useTrackGestures } from "../../gestures/useTrackGestures";
import { showNotice } from "../env/notices";
import { usePagesPlayer } from "../env/pagesPlayer";
import { useSaySelectionBar } from "./selectionBarShown";
import { usePageMetrics } from "../ui/pageStyle";
import { useSelectionActions } from "./useSelectionActions";

const ICONS: Readonly<Record<string, IconName>> = {
  addToPlaylist: "playlist-regular", playNext: "list_plus-regular", enqueue: "queue-regular", like: "heart-regular", unlike: "heart_break-regular", remove: "minus_circle-regular",
};

interface Props {
  count: number;
  total: number;
  /** Les titres choisis, dans l'ordre de la liste. */
  tracks: readonly MusicTrack[];
  onSelectAll: () => void;
  onDone: () => void;
  /** « Retirer » d'une playlist que le compte peut modifier ; absent : pas offert. */
  onRemove?: () => void;
}

export function MobileSelectionBar({ count, total, tracks, onSelectAll, onDone, onRemove }: Props) {
  const { t } = useTranslation("music");
  const { t: tl } = useTranslation("musicLists");
  const { mode } = useSkin();
  useSaySelectionBar();
  const { left, right } = useGutters();
  const { bottomInset } = usePageMetrics();
  const player = usePagesPlayer();
  const gestures = useTrackGestures();
  const { actions, like } = useSelectionActions(tracks, !!onRemove);
  const run = (id: string) => {
    haptic("tap");
    if (id === "addToPlaylist") openPlaylistChooser(tracks.filter(gestures.canAddToPlaylist));
    else if (id === "playNext" || id === "enqueue") {
      player?.[id](tracks);
      showNotice("success", t(id === "playNext" ? "selection.playNext" : "selection.queued", { count: tracks.length }));
    } else if (id === "remove") onRemove?.();
    else {
      const touched = new Set(like.keys);
      for (const track of tracks) if (touched.has(track.key)) gestures.toggleLike(track, { quiet: true });
      showNotice("success", t(like.liked ? "selection.liked" : "selection.unliked", { count: touched.size }));
    }
    onDone();
  };
  return (
    <View style={[st.bar, { left: left - 8, right: right - 8, bottom: Math.max(12, bottomInset - 14), boxShadow: FLOAT_SHADOW[mode] }]}>
      <Glass radius={26} weight="bar" />
      <View style={st.head}>
        <Txt kind="strong" accessibilityLiveRegion="polite">{count === 0 ? t("selection.none") : t("selection.count", { count })}</Txt>
        {count < total ? <TextLink tone="key" onPress={onSelectAll}>{t("selection.selectAll")}</TextLink> : null}
      </View>
      {actions.length > 0 ? (
        <View accessibilityRole="toolbar" accessibilityLabel={t("selection.toolbar")} style={st.actions}>
          {actions.map(({ id, label, destructive }) => {
            const tone = destructive ? "bad" : "ink";
            return (
              <Press key={id} label={t(label)} onPress={() => run(id)} style={st.action}>
                <Icon name={ICONS[id] ?? "queue-regular"} size={21} tone={tone} />
                <Txt kind="tag" tone={tone} lines={1} center maxFontSizeMultiplier={1.15}>{id === "like" || id === "unlike" ? t(label) : tl(`short.${id}`)}</Txt>
              </Press>
            );
          })}
        </View>
      ) : null}
    </View>
  );
}

const st = StyleSheet.create({
  bar: { position: "absolute", zIndex: 20, borderRadius: 26, paddingHorizontal: 14, paddingVertical: 12, gap: 8 },
  head: { flexDirection: "row", alignItems: "center", justifyContent: "space-between", minHeight: 30, paddingHorizontal: 6 },
  actions: { flexDirection: "row" },
  action: { flex: 1, minHeight: 56, alignItems: "center", justifyContent: "center", gap: 6, paddingHorizontal: 3 },
});
