/**
 * Le pied d'Octave sur tablette : la musique en cours sous les pages, à la largeur de l'écran. Il remplace le mini-lecteur de
 * la colonne, qui sert dans les films. Il porte les couleurs de la pochette.
 */
import { memo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import { FLOAT_SHADOW, Picture, Press, RoundButton, SkinProvider, Txt, useKitSize, useSkin } from "@/kit";
import { Sheet } from "@/kit/shell";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { MusicGlass } from "../MusicGlass";
import { TrackMenu } from "../menu/TrackMenu";
import { openListening } from "../openListening";
import { QueueSheet } from "../queue/QueuePanel";
import { TrackGestures } from "../screen/NowTitle";
import { Timeline } from "../screen/Timeline";
import { Transport } from "../screen/Transport";
import { stopMusic } from "../stopMusic";
import { useCover } from "../useCover";
import { useMusic } from "../useMusic";
import { useMusicFace } from "../useMusicFace";

export const DOCK = { height: 78, side: 16, radius: 26 } as const;

export const MusicDock = memo(function MusicDock({ left }: { left: number }) {
  const track = useMusic((view) => view.snapshot.current);
  const safe = useSafeAreaInsets();
  const face = useMusicFace();
  if (!track) return null;
  return (
    <View pointerEvents="box-none" style={[st.place, { left: left + 10, bottom: Math.max(14, safe.bottom) }]}>
      <SkinProvider face={face}><Dock track={track} /></SkinProvider>
    </View>
  );
});

function Dock({ track }: { track: MusicTrack }) {
  const { t } = useTranslation("music");
  const { wide } = useKitSize();
  const { mode } = useSkin();
  const [open, setOpen] = useState<"menu" | "queue" | null>(null);
  const cover = useCover(useMusic((view) => view.artwork), track.artworkUrl);
  const artist = useMusic((view) => view.artist);
  const notice = useMusic((view) => view.notice);
  const close = () => setOpen(null);
  return (
    <View style={[st.dock, { boxShadow: FLOAT_SHADOW[mode] }]}>
      <MusicGlass radius={DOCK.radius} />
      <View style={st.row}>
        <Press
          label={t("listening.open", { title: [track.title, artist].filter(Boolean).join(", ") })} holdLabel={t("listening.more")}
          scale={0.985} onPress={openListening} onLongPress={() => setOpen("menu")} style={[st.title, { width: wide ? 210 : 172 }]}
        >
          <View style={st.cover}><Picture source={cover} shape="square" radius={14} icon="music_notes-regular" /></View>
          <View style={st.words}>
            <Txt kind="strong" lines={1}>{track.title}</Txt>
            <Txt kind="cardNote" tone={notice ? "key" : "ink2"} lines={1}>{notice ? t(notice) : artist}</Txt>
          </View>
        </Press>
        <Transport small />
        <Timeline bars={wide ? 84 : 48} height={40} inline />
        <TrackGestures track={track} heartOnly size={40} />
        <RoundButton kind="quiet" size={40} icon="queue-regular" label={t("queue.title")} onPress={() => setOpen("queue")} />
        <RoundButton kind="quiet" size={40} icon="x-bold" label={t("listening.stop")} onPress={stopMusic} />
      </View>
      <Sheet visible={open === "menu"} onClose={close} label={track.title}><TrackMenu track={track} onDone={close} /></Sheet>
      <Sheet visible={open === "queue"} onClose={close} label={t("queue.title")}><QueueSheet /></Sheet>
    </View>
  );
}

const st = StyleSheet.create({
  place: { position: "absolute", right: DOCK.side, height: DOCK.height },
  dock: { flex: 1, borderRadius: DOCK.radius, borderCurve: "continuous" },
  row: { flex: 1, flexDirection: "row", alignItems: "center", gap: 14, paddingLeft: 12, paddingRight: 14 },
  title: { flexDirection: "row", alignItems: "center", gap: 12, minHeight: 54 },
  cover: { width: 54 },
  words: { flex: 1, minWidth: 0 },
});
