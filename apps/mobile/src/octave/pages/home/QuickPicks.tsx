/**
 * Octave mobile — « Écoutés récemment », juste sous le mot d'accueil : des tuiles à relancer d'un appui, la série reprend à ce titre. Deux
 * colonnes au téléphone, trois sur tablette, deux rangées PLEINES au plus. Celle qui joue se reconnaît.
 */
import { memo, useCallback } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { Grid, Press, Section, Txt, useKitSize, useSkin } from "@/kit";
import { haptic } from "@/utils/haptics";
import { openTrackSheet } from "../actions/trackSheetStore";
import { usePagesCurrentKey, usePagesPlayer } from "../env/pagesPlayer";
import { playTrack } from "../env/playFrom";
import { Artwork } from "../ui/Artwork";
import { NowPlayingBars } from "../ui/NowPlayingBars";
import { artOf } from "../ui/rowArt";
import { quickPicksShown } from "./quickPicksRule";

const CONTEXT = "home:recent";
const SIDE = 56;

const Tile = memo(function Tile({ track, index, list, playing }: { track: MusicTrack; index: number; list: readonly MusicTrack[]; playing: boolean }) {
  const { t } = useTranslation("music");
  const { styles } = useSkin();
  const player = usePagesPlayer();
  const play = useCallback(() => playTrack(player, list, index, CONTEXT), [index, list, player]);
  const hold = useCallback(() => { haptic("longPress"); openTrackSheet({ track, list, contextId: CONTEXT }); }, [list, track]);
  const artists = track.artists.map((artist) => artist.name).join(", ");
  return (
    <Press label={t("track.play", { title: track.title })} hint={artists} state={{ selected: playing }} onPress={play} onLongPress={hold} holdLabel={t("track.more", { title: track.title })}>
      <Animated.View style={[st.tile, styles.fill.fill]}>
        <Artwork url={track.artworkUrl} art={artOf(track)} size={SIDE} radius={0} />
        <View style={st.words}>
          <Txt kind="chip" tone={playing ? "key" : "ink"} lines={1}>{track.title}</Txt>
          <Txt kind="cardNote" tone="ink3" lines={1}>{artists}</Txt>
        </View>
        {playing ? <NowPlayingBars /> : null}
      </Animated.View>
    </Press>
  );
});

export const QuickPicks = memo(function QuickPicks({ tracks }: { tracks: readonly MusicTrack[] }) {
  const { t } = useTranslation("music");
  const { pad } = useKitSize();
  const current = usePagesCurrentKey();
  const columns = pad ? 3 : 2;
  const shown = tracks.slice(0, quickPicksShown(tracks.length, columns)).map((track, index) => ({ track, index }));
  return (
    <Section title={t("home.recentlyPlayed")} style={st.first}>
      {/* `min` au-delà de la page : le nombre de colonnes est celui de la règle, jamais davantage. */}
      <Grid items={shown} keyOf={({ track }) => track.key} render={({ track, index }) => <Tile track={track} index={index} list={tracks} playing={current === track.key} />} columns={columns} min={9999} gap={10} />
    </Section>
  );
});

const st = StyleSheet.create({
  first: { marginTop: 22 },
  tile: { height: SIDE, flexDirection: "row", alignItems: "center", gap: 11, borderRadius: 14, overflow: "hidden", paddingRight: 12 },
  words: { flex: 1, minWidth: 0, gap: 1 },
});
