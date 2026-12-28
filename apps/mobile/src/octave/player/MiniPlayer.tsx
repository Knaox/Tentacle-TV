/**
 * LE MINI-LECTEUR DE L'APP, posé par la coquille (`kit/shell`) dans les deux modes : au-dessus de la barre, glissé entre
 * l'onglet et la loupe quand elle se replie, dans la colonne d'une tablette (repliée : la pochette seule). Un appui ouvre « À
 * l'écoute » sans changer de mode ; de côté, un autre titre ; vers le bas ou par sa croix, la musique s'arrête ; un appui long
 * ouvre ses gestes.
 */
import { memo, useState, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { GestureDetector } from "react-native-gesture-handler";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Icon, Picture, Press, RoundButton, Txt, glassInks, useSkin } from "@/kit";
import { MorphGlass } from "@/kit/shell/MorphGlass";
import { Sheet, type MiniLayout, type MiniPlayerProps } from "@/kit/shell";
import { TrackMenu } from "./menu/TrackMenu";
import { music } from "./music";
import { openListening } from "./openListening";
import { PlayedLine } from "./PlayedLine";
import { stopMusic } from "./stopMusic";
import { useCover } from "./useCover";
import { useMiniGestures } from "./useMiniGestures";
import { useMusic } from "./useMusic";

export const MiniPlayer = memo(function MiniPlayer({ layout }: MiniPlayerProps) {
  const track = useMusic((view) => view.snapshot.current);
  const [menu, setMenu] = useState(false);
  if (!track) return null;
  const close = () => setMenu(false);
  const hold = () => setMenu(true);
  return (
    <>
      {layout === "columnThin" ? <CoverAlone onHold={hold} /> : <Mini layout={layout} onHold={hold} />}
      <Sheet visible={menu} onClose={close} label={track.title}><TrackMenu track={track} onDone={close} /></Sheet>
    </>
  );
});

const COVER = { bar: 44, folded: 40, column: 38 } as const;
/**
 * Lecture, suivant, croix. Repliée entre l'onglet et la loupe, la barre n'a pas la place du suivant : le glisser de côté y suffit.
 * Dans la colonne, ils se serrent (44 points sous le doigt quand même) : c'est le titre qui doit se lire.
 */
const BUTTON = { bar: 40, folded: 38, column: 30 } as const;
const CROSS = { bar: 34, folded: 30, column: 26 } as const;
const RADIUS = { bar: 29, folded: 31, column: 16 } as const;

function useTitles() {
  const { t } = useTranslation("music");
  const title = useMusic((view) => view.snapshot.current?.title ?? "");
  const artist = useMusic((view) => view.artist);
  const notice = useMusic((view) => view.notice);
  return { title, artist, notice: notice ? t(notice) : null, spoken: [title, artist].filter(Boolean).join(", ") };
}

function Cover({ size, radius }: { size: number; radius: number }) {
  const uri = useCover(useMusic((view) => view.artwork), useMusic((view) => view.snapshot.current?.artworkUrl));
  return <View style={{ width: size }}><Picture source={uri} shape="square" radius={radius} icon="music_notes-regular" priority="high" /></View>;
}

const Mini = memo(function Mini({ layout, onHold }: { layout: Exclude<MiniLayout, "columnThin">; onHold: () => void }) {
  const { t } = useTranslation("music");
  const { title, artist, notice, spoken } = useTitles();
  const playing = useMusic((view) => view.snapshot.wantsPlay);
  const hasNext = useMusic((view) => view.hasNext);
  const column = layout === "column";
  // Sur le verre de la barre, un mot se lit à l'encre ; dans la colonne, la peau suffit.
  const { mode } = useSkin();
  const word = glassInks(mode).word;
  const [width, setWidth] = useState(0);
  const { gesture, content, whole, leave } = useMiniGestures({ hasNext, lifts: !column });
  const radius = RADIUS[layout];
  return (
    <GestureDetector gesture={gesture}>
      <Animated.View style={[st.fill, whole]} onLayout={(event) => setWidth(event.nativeEvent.layout.width)}>
        <Ground column={column} radius={radius}>
          <Animated.View style={[st.words, content]}>
            <Press label={t("listening.open", { title: spoken })} holdLabel={t("listening.more")} onPress={openListening} onLongPress={onHold} scale={0.985} style={[st.open, column && st.openColumn]}>
              <Cover size={COVER[layout]} radius={column ? 10 : COVER[layout] / 2} />
              <View style={st.titles}>
                <Txt kind={column ? "card" : "strong"} lines={1} maxFontSizeMultiplier={1.15}>{title}</Txt>
                <Txt kind="cardNote" tone={column ? (notice ? "key" : "ink2") : word} lines={1} maxFontSizeMultiplier={1.15}>{notice ?? artist}</Txt>
              </View>
            </Press>
          </Animated.View>
          <RoundButton kind="quiet" size={BUTTON[layout]} icon={playing ? "pause-fill" : "play-fill"} label={t(playing ? "player.pause" : "player.play")} onPress={music.toggle} />
          {layout === "folded" ? null : <RoundButton kind="quiet" size={BUTTON[layout]} icon="skip_forward-fill" label={t("player.next")} disabled={!hasNext} onPress={music.next} />}
          <RoundButton kind="quiet" size={CROSS[layout]} icon="x-bold" label={t("listening.stop")} onPress={leave} />
          {width > 0 ? <PlayedLine width={width} /> : null}
        </Ground>
      </Animated.View>
    </GestureDetector>
  );
});

/** Son fond : le verre de la barre au téléphone, un creux de la colonne sur tablette. Ce qui dépasse des coins se coupe. */
function Ground({ column, radius, children }: { column: boolean; radius: number; children: ReactNode }) {
  const { styles } = useSkin();
  return (
    <>
      {column ? <Animated.View style={[StyleSheet.absoluteFill, { borderRadius: radius }, styles.fill.fill]} /> : <MorphGlass radius={radius} />}
      <View style={[st.row, column ? st.rowColumn : st.rowBar, { borderRadius: radius }]}>{children}</View>
    </>
  );
}

function CoverAlone({ onHold }: { onHold: () => void }) {
  const { t } = useTranslation("music");
  const { spoken } = useTitles();
  const { styles } = useSkin();
  const playing = useMusic((view) => view.snapshot.wantsPlay);
  return (
    <View style={st.alone}>
      <Press label={t("listening.open", { title: spoken })} holdLabel={t("listening.more")} onPress={openListening} onLongPress={onHold}>
        <Cover size={46} radius={12} />
        {/* La pochette seule ne dit pas si elle joue : une pastille le dit. */}
        <Animated.View style={[st.state, styles.fill.bg1]}><Icon name={playing ? "play-fill" : "pause-fill"} size={9} tone="key" /></Animated.View>
      </Press>
      <Press label={t("listening.stop")} onPress={stopMusic} hitSlop={10} style={[st.cross, styles.fill.bg1]}><Icon name="x-bold" size={10} tone="ink" /></Press>
    </View>
  );
}

const st = StyleSheet.create({
  fill: { flex: 1 },
  row: { flex: 1, flexDirection: "row", alignItems: "center", overflow: "hidden", borderCurve: "continuous" },
  rowBar: { paddingLeft: 7, paddingRight: 8 },
  rowColumn: { paddingLeft: 7, paddingRight: 6 },
  words: { flex: 1, minWidth: 0 },
  open: { flexDirection: "row", alignItems: "center", gap: 11, minHeight: 50 },
  openColumn: { gap: 8 },
  titles: { flex: 1, minWidth: 0 },
  alone: { flex: 1, alignItems: "center", justifyContent: "center" },
  cross: { position: "absolute", right: 0, top: -2, width: 22, height: 22, borderRadius: 11, alignItems: "center", justifyContent: "center" },
  state: { position: "absolute", right: -4, bottom: -4, width: 18, height: 18, borderRadius: 9, alignItems: "center", justifyContent: "center" },
});
