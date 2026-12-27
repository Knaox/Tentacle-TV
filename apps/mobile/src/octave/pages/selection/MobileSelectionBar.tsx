/**
 * Octave mobile — la barre d'une sélection, un verre posé au-dessus des onglets et du mini-lecteur : combien de titres, « Tout
 * sélectionner », puis les gestes que décrit le modèle PARTAGÉ (`selectionActions`, le même que le bureau). Une icône et son mot
 * par geste, sous le pouce. Un geste fait, la sélection se ferme.
 */
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { likeOverrideOf, openPlaylistChooserForMany } from "@tentacle-tv/api-client";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { bulkLikePlan, isDestructiveSelectionAction, SELECTION_ACTION_LABEL, selectionActions, type SelectionActionId } from "@tentacle-tv/shared/octave";
import { FLOAT_SHADOW, Glass, Icon, Press, TextLink, Txt, useGutters, useSkin, type IconName } from "@/kit";
import { haptic } from "@/utils/haptics";
import { showNotice } from "../env/notices";
import { usePagesPlayer } from "../env/pagesPlayer";
import { useMobileTrackActions } from "../env/useMobileActionsUi";
import { useSaySelectionBar } from "./selectionBarShown";
import { usePageMetrics } from "../ui/pageStyle";

const ICONS: Record<SelectionActionId, IconName> = {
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
  const actions = useMobileTrackActions();
  const likes = bulkLikePlan(tracks, (track) => likeOverrideOf(track.key) ?? track.favorite, actions.canLike);
  const ids = selectionActions({
    count, canAddToPlaylist: tracks.some(actions.canAddToPlaylist), canQueue: player !== null,
    like: likes.tracks.length > 0 ? { liked: likes.liked } : null, canRemove: !!onRemove,
  });
  const run = (id: SelectionActionId) => {
    haptic("tap");
    if (id === "addToPlaylist") openPlaylistChooserForMany(tracks.filter(actions.canAddToPlaylist));
    else if (id === "playNext" || id === "enqueue") {
      player?.[id](tracks);
      showNotice("success", t(id === "playNext" ? "selection.playNext" : "selection.queued", { count: tracks.length }));
    } else if (id === "remove") onRemove?.();
    else {
      for (const track of likes.tracks) void actions.toggleLike(track, { quiet: true });
      showNotice("success", t(likes.liked ? "selection.liked" : "selection.unliked", { count: likes.tracks.length }));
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
      {ids.length > 0 ? (
        <View accessibilityRole="toolbar" accessibilityLabel={t("selection.toolbar")} style={st.actions}>
          {ids.map((id) => {
            const tone = isDestructiveSelectionAction(id) ? "bad" : "ink";
            return (
              <Press key={id} label={t(SELECTION_ACTION_LABEL[id])} onPress={() => run(id)} style={st.action}>
                <Icon name={ICONS[id]} size={21} tone={tone} />
                <Txt kind="tag" tone={tone} lines={1} center maxFontSizeMultiplier={1.15}>{id === "like" ? t(SELECTION_ACTION_LABEL[id]) : tl(`short.${id}`)}</Txt>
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
