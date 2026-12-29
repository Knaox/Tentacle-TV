import { memo, useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import type { OfflineReadyRow } from "@tentacle-tv/core/generated/OfflineReadyRow";
import { Icon, Picture, PictureProgress, Press, RoundButton, SwipeRow, Title, Txt, useKitSize } from "@/kit";
import { useSwipeRow } from "@/kit/motion";
import { aimPlayer, openPlayer } from "@/player/openPlayer";
import { artUri } from "../engine/deviceFiles";
import { lineText, type Say } from "../parts/words";
import { ReadyRowSheet } from "./ReadyRowSheet";
import { removeTitles } from "./removeTitles";
import { hasAll, type Selection } from "./useSelection";

/**
 * Un titre prêt : l'appui ouvre sa fiche, le bouton le lit. Glissée vers la droite la ligne se lit, vers la gauche elle
 * quitte l'appareil ; l'appui long ouvre tous ses gestes. Pendant qu'on choisit, la ligne se coche.
 */
export const ReadyRow = memo(function ReadyRow({ row, selection }: { row: OfflineReadyRow; selection: Selection }) {
  const { t } = useTranslation(["offline", "downloads"]);
  const router = useRouter();
  const { pad } = useKitSize();
  const [asked, setAsked] = useState(false);
  const choosing = selection.chosen !== null;
  const on = selection.chosen !== null && hasAll(selection.chosen, row.files);
  const play = useCallback(() => openPlayer(row.playItemId), [row.playItemId]);
  const remove = useCallback(() => void removeTitles(row.files, t as Say), [row.files, t]);
  const swipe = useSwipeRow({ onLeft: remove, removesLeft: true, onRight: play, enabled: !choosing });
  const open = (): void => {
    if (choosing) selection.toggle(row.files);
    // Une série dont la fiche n'a pas d'adresse : ses épisodes sont dans la feuille.
    else if (row.detailId) router.push(`/media/${row.detailId}`);
    else setAsked(true);
  };
  const note = lineText(row.note, t as Say);
  return (
    <SwipeRow swipe={swipe}>
      <View style={st.row}>
        <Press
          label={`${row.title}, ${note}`} role={choosing ? "checkbox" : "button"} state={choosing ? { checked: on } : undefined} scale={0.985}
          onPress={open} onLongPress={choosing ? undefined : () => setAsked(true)} holdLabel={t("offline:moreActions")} style={st.main}
        >
          <Picture source={artUri(row.poster)} name={row.title} radius={9} origin={choosing || !row.detailId ? undefined : `media:${row.detailId}`} style={{ width: pad ? 66 : 52 }}>
            {row.percent ? <PictureProgress value={row.percent / 100} inset={6} /> : null}
          </Picture>
          <View style={st.words}>
            <Title size="item" lines={2}>{row.title}</Title>
            <Txt kind="note" tone="ink3" num lines={2}>{note}</Txt>
          </View>
        </Press>
        {choosing
          ? <Icon name={on ? "check_circle-fill" : "circle_dashed-regular"} size={26} tone={on ? "key" : "ink3"} />
          : <RoundButton size={44} icon="play-fill" label={t("offline:playNamed", { title: row.title })} onPressIn={() => aimPlayer(row.playItemId)} onPress={play} />}
      </View>
      <ReadyRowSheet row={row} visible={asked} onClose={() => setAsked(false)} />
    </SwipeRow>
  );
});

const st = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center", gap: 14, paddingVertical: 11 },
  main: { flex: 1, flexDirection: "row", alignItems: "center", gap: 14 },
  words: { flex: 1, gap: 2 },
});
