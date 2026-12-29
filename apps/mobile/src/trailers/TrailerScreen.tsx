import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Pressable, StyleSheet, View } from "react-native";
import { StatusBar } from "expo-status-bar";
import { useLocalSearchParams } from "expo-router";
import { useKeepAwake } from "expo-keep-awake";
import { NavigationInk } from "@/kit/shell/NavigationInk";
import { useTranslation } from "react-i18next";
import Animated, { useAnimatedStyle, useSharedValue, withTiming } from "react-native-reanimated";
import { Button, GRAPHITE, SkinProvider, Spinner, Title, Txt } from "@/kit";
import { useScreenReaderEnabled } from "@/hooks/useScreenReaderEnabled";
import { useScreenBack } from "@/kit/navigation";
import { tellMusic } from "@/octave/player";
import { TrailerHud } from "./TrailerHud";
import { parseTrailerRoute } from "./trailerRoute";
import { TrailerVideo, type TrailerVideoHandle } from "./TrailerVideo";
import { useTrailerShow } from "./useTrailerShow";

/** Les commandes se retirent seules ; en pause, elles restent. */
const QUIET_MS = 3500;

/**
 * LES BANDES-ANNONCES, lues dans l'app et sans publicité, l'une après l'autre. L'image d'abord : les commandes s'effacent,
 * un toucher les ramène, on tire vers le bas pour fermer. Le moteur conduit la file ; la musique se tait et attend.
 */
export function TrailerScreen() {
  useKeepAwake();
  const { t } = useTranslation(["common", "titleMobile"]);
  const params = useLocalSearchParams();
  const route = useMemo(() => parseTrailerRoute(params), [params]);
  const { back } = useScreenBack();
  const show = useTrailerShow(route, back);
  const video = useRef<TrailerVideoHandle>(null);
  const progress = useSharedValue(0);
  const [length, setLength] = useState(0);
  const [paused, setPaused] = useState(false);
  const [muted, setMuted] = useState(false);
  const [awake, setAwake] = useState(true);
  // La vidéo dont la première image est venue : avant elle, un écran noir ne se distinguerait pas d'une panne.
  const [seen, setSeen] = useState<string | null>(null);
  const key = show.entry?.key ?? null;
  const waits = !show.play || seen !== key;
  // Elle se fait entendre : la musique se met en pause. Muette, elle ne dit rien.
  const heard = !waits && !muted && !paused;
  useEffect(() => { if (heard) void tellMusic("video"); }, [heard]);

  // Le geste le plus récent repousse l'effacement.
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const wake = useCallback(() => {
    setAwake(true);
    clearTimeout(timer.current);
    timer.current = setTimeout(() => setAwake(false), QUIET_MS);
  }, []);
  useEffect(() => { wake(); return () => clearTimeout(timer.current); }, [wake, key]);
  // La voisine n'hérite ni de la durée, ni de la place, ni de la pause de la précédente.
  useEffect(() => { setLength(0); setPaused(false); progress.value = 0; }, [key, progress]);
  // Un lecteur d'écran ne peut pas rappeler des commandes effacées : elles restent.
  const reader = useScreenReaderEnabled();
  const visible = awake || paused || waits || reader;
  const veil = useAnimatedStyle(() => ({ opacity: withTiming(visible ? 1 : 0, { duration: 220 }) }), [visible]);

  const seek = useCallback((seconds: number) => { wake(); video.current?.seek(seconds); }, [wake]);
  const url = show.subtitle ? show.play?.subtitles.find((track) => track.lang === show.subtitle)?.url ?? null : null;

  return (
    <SkinProvider face={GRAPHITE} mode="dark">
      {/* L'heure est sur du noir, quelle que soit la page dessous ; elle s'efface avec les commandes. */}
      <StatusBar style="light" hidden={!visible} hideTransitionAnimation="fade" />
      <NavigationInk ink="light" />
      <View style={st.root}>
        {show.play ? (
          <TrailerVideo
            ref={video} stream={show.play.stream} patienceMs={show.play.patienceMs} headers={show.play.headers} paused={paused} muted={muted} subtitleUrl={url} progress={progress}
            onLength={setLength} onStarted={() => { setSeen(key); wake(); show.onStarted(); }} onFailed={show.onFailed} onEnded={show.onEnded}
          />
        ) : null}
        <Pressable accessible={false} style={StyleSheet.absoluteFill} onPress={() => (visible && !paused ? setAwake(false) : wake())} />
        {show.status === "empty" ? (
          <View style={st.center}>
            <Title size="card" center>{t("titleMobile:noTrailer")}</Title>
            <Txt tone="ink2" center>{t("trailerFailed")}</Txt>
            <Button kind="white" onPress={back}>{t("close")}</Button>
          </View>
        ) : (
          <>
            {waits ? <View pointerEvents="none" style={st.center}><Spinner size={34} /></View> : null}
            <Animated.View pointerEvents={visible ? "box-none" : "none"} style={[StyleSheet.absoluteFill, veil]}>
              <TrailerHud
                show={show} waits={waits} paused={paused} muted={muted} progress={progress} length={length} onClose={back} onSeek={seek}
                onPause={() => { wake(); setPaused(!paused); }} onMute={() => { wake(); setMuted(!muted); }}
              />
            </Animated.View>
          </>
        )}
      </View>
    </SkinProvider>
  );
}

const st = StyleSheet.create({
  root: { flex: 1, backgroundColor: "#000000" },
  center: { ...StyleSheet.absoluteFillObject, alignItems: "center", justifyContent: "center", gap: 14, padding: 28 },
});
