import { useLayoutEffect } from "react";
import { Image, StyleSheet, View } from "react-native";
import type { MediaItem, MediaStream, QualityPreset } from "@tentacle-tv/shared";
import { formatTrackLabel } from "../../../../src/utils/playerHelpers";
import { PageBody } from "../../../../src/redesign/motion/PageBody";
import { pageDepth } from "../../../../src/redesign/motion/pageDepth";
import { PlayerChromeView, type PlayerChromeViewProps } from "../../../../src/redesign/screens/player/PlayerChromeView";
import { wallClock } from "../../../../src/redesign/screens/player/formatClock";
import { scrubSay, skipPillLabel } from "../../../../src/redesign/screens/player/playerLabels";
import { TIMELINE_WIDTH } from "../../../../src/redesign/screens/player/playerLayout";
import type { PlayerTimeline } from "../../../../src/redesign/screens/player/playerTypes";
import { TrailerView } from "../../../../src/redesign/screens/trailer/TrailerView";
import {
  buildEndScreen, buildPlayerMedia, buildStillWatching, buildUpNext,
} from "../../../../src/redesignWiring/player/playerChromeModels";
import { buildEpisodesPanel, buildSettingsPanel, buildTracksPanel } from "../../../../src/redesignWiring/player/playerPanelModels";
import { panelOf } from "../../../../src/redesignWiring/player/playbackTroubleModel";
import { trailerKicker } from "../../../../src/redesignWiring/trailer/trailerKicker";
import { DEMO, DEMO_EPISODES, demoImage, demoItem, demoSkin, demoTitle } from "../../data/demo/demoData";
import { playerLabels, t } from "../../data/playerModels";
import type { BenchScene } from "../types";
import { lettre } from "./lettreScene";

/**
 * Les pages 39 à 50 : le lecteur, à la lettre de l'artefact — ses titres, ses
 * images, ses temps, passés par les projections de l'app.
 */

// L'heure de la référence (`reference-posee/`) : 20 h 34 et quelques secondes.
wallClock.now = () => new Date(2026, 9, 7, 20, 34, 10).getTime();

const FR = "fr-FR";
const LLAMIGOS = 2;
const TOS_SECONDS = Math.round(demoTitle("tos").minutes * 60);
const EPISODE_SECONDS = DEMO_EPISODES[LLAMIGOS].minutes * 60;

/** Une position en part de la durée ; le chargé, tel que la barre le dessine, `loaded` fois sa largeur. */
function timelineAt(duration: number, part: number, loaded: number, segments?: PlayerTimeline["segments"]): PlayerTimeline {
  return { position: Math.round(duration * part), duration, buffered: duration * (loaded - 11 / TIMELINE_WIDTH), segments };
}

const TRANSPORT = { hasPrevious: false, hasNext: false, hasEpisodes: false, seekBackSeconds: 10, seekForwardSeconds: 30 };
const SERIES_TRANSPORT = { ...TRANSPORT, hasPrevious: true, hasNext: true, hasEpisodes: true };

const filmStage = (): PlayerChromeViewProps => ({
  media: buildPlayerMedia(demoItem("tos"), demoImage("tos1"), t),
  labels: playerLabels(),
  phase: { kind: "playing" },
  timeline: timelineAt(TOS_SECONDS, 0.27, 0.53),
  transport: TRANSPORT,
  paused: false,
  osdVisible: true,
});

const episodeStage = (): PlayerChromeViewProps => ({
  ...filmStage(),
  media: buildPlayerMedia(demoItem("cam3"), undefined, t),
  timeline: timelineAt(EPISODE_SECONDS, 0.52, 0.78, [{ start: 0, end: EPISODE_SECONDS * 0.09 }, { start: EPISODE_SECONDS * 0.88, end: EPISODE_SECONDS }]),
  transport: SERIES_TRANSPORT,
});

/**
 * Sous un volet, la page recule ; la référence, elle, est prise à l'arrêt : la
 * page y est à sa place. On l'y remet donc, le temps de la photo — les scènes
 * `lecteur/pistes`, `lecteur/episodes` la montrent reculée.
 */
function Stage({ frame, ...props }: PlayerChromeViewProps & { frame: string }) {
  useLayoutEffect(() => {
    pageDepth.value = 0;
  }, []);
  return (
    <View style={styles.stage}>
      <PageBody>
        <Image source={{ uri: demoImage(frame) }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} />
      </PageBody>
      <PlayerChromeView {...props} />
    </View>
  );
}

const track = (index: number, stream: Partial<MediaStream>) => {
  const full = { Index: index, Codec: "eac3", IsDefault: false, ...stream } as MediaStream;
  return { index, label: formatTrackLabel(full), stream: full };
};
const AUDIO = [
  track(1, { Type: "Audio", Language: "eng", Channels: 8, DisplayTitle: "English - Dolby Digital+ - Atmos", Profile: "Dolby Digital Plus + Dolby Atmos" }),
  track(2, { Type: "Audio", Language: "fre", Channels: 6, Title: "VFF" }),
];
const SUBTITLES = [
  track(3, { Type: "Subtitle", Language: "fre", Codec: "subrip" }),
  track(4, { Type: "Subtitle", Language: "fre", Codec: "subrip", IsForced: true }),
  track(5, { Type: "Subtitle", Language: "eng", Codec: "subrip" }),
];
const MB = 1_000_000;
const LADDER = ([
  ["original", null], ["quality1080pHigh", 12], ["quality1080p", 8], ["quality720p", 4], ["quality540p", 2], ["quality360p", 1],
] as const).map(([key, rate]): QualityPreset => ({ key, bitrate: rate === null ? null : rate * MB, width: null, height: null }));

const SEASONS = [
  { ...demoItem("cam"), Id: "cam-s1", Name: "Saison 1", RecursiveItemCount: 3 },
  { ...demoItem("cam"), Id: "cam-s0", Name: "Spéciaux", RecursiveItemCount: 2 },
] as MediaItem[];

const nextUp = () => buildUpNext({ next: demoItem("cam3"), imageUri: demoImage("cam3"), countdownSeconds: 8, autoPlay: true, t });

/** Une scène du lecteur : son image, et ce qui change de l'habillage de base. */
const player = (id: string, label: string, focus: string | string[], frame: string, props: () => PlayerChromeViewProps, more: string[] = []) =>
  lettre(id, label, { focus, images: [frame, ...more].map(demoImage), render: () => <Stage frame={frame} {...props()} /> });

export const LECTEUR: BenchScene[] = [
  lettre("bande-annonce", "Une bande-annonce", {
    focus: ["trailer:playpause", "trailer:timeline", "trailer:close"],
    images: [demoImage("tos3")],
    render: () => (
      <TrailerView
        state="playing"
        title={demoTitle("tos").title}
        kicker={trailerKicker("Bande-annonce VOSTFR", [demoTitle("tos").title], "fr", t)}
        backdropUri={demoImage("tos3")}
        timeline={{ position: 0.32 * 54, duration: 54, buffered: 54 * (0.8 - 11 / TIMELINE_WIDTH) }}
        tools={{ subtitles: true, quality: true }}
      />
    ),
  }),
  player("lecteur-chargement", "L'ouverture d'un film", "loading:back", "tos1", () => ({ ...filmStage(), phase: { kind: "resolving" } })),
  player("lecteur", "La lecture", ["player:playpause", "player:scrub", "player:tracks"], "tos", filmStage),
  player("lecteur-avance", "Avancer, reculer", "aucun", "tos", () => ({
    ...filmStage(),
    timeline: timelineAt(TOS_SECONDS, 0.27, 0.84),
    scrub: { target: Math.round(TOS_SECONDS * 0.58), frame: { uri: demoImage("tos2") }, say: scrubSay(t, { outcome: "resume", remaining: 5 }, 0) },
  }), ["tos2"]),
  player("lecteur-intro", "Passer l'intro", ["player:skip", "player:skip-dismiss"], "cam", () => ({
    ...episodeStage(),
    osdVisible: false,
    skip: { kind: "segment", label: skipPillLabel(t, "skipIntro", 5), countdown: { remaining: 5, total: 5 / 0.54 }, refusable: true },
  })),
  player("lecteur-episodes", "Les épisodes", ["episodes:episode:2", "episodes:season:0"], "cam3", () => ({
    ...episodeStage(),
    panel: {
      kind: "episodes",
      episodes: buildEpisodesPanel({
        seriesTitle: demoTitle("cam").title, seasons: SEASONS, activeSeasonId: "cam-s1", episodes: DEMO.list("episodes"), currentEpisodeId: "cam3",
        loading: false, image: (id) => DEMO.image(id, "Primary"), t,
      }),
    },
  }), ["cam1", "cam2"]),
  player("lecteur-pistes", "Les pistes", ["tracks:audio:1", "tracks:subtitle:3"], "tos", () => ({
    ...filmStage(),
    panel: { kind: "tracks", tracks: buildTracksPanel({ audio: AUDIO, subtitles: SUBTITLES, audioIndex: 1, subtitleIndex: 3, t, locale: FR }) },
  })),
  player("lecteur-qualite", "La qualité", "settings:quality:original", "tos", () => ({
    ...filmStage(),
    panel: {
      kind: "settings",
      settings: buildSettingsPanel({
        qualityKey: "original", qualityPresets: LADDER, source: { resolution: "4K", isHDR: true, isDolbyVision: false, isDolbyAtmos: true },
        sourceBitrate: 42 * MB, autoCap: false, t, locale: FR,
      }),
    },
  })),
  player("lecteur-suivant", "À suivre", ["upnext:play", "upnext:dismiss"], "cam2", () => ({ ...episodeStage(), osdVisible: false, upNext: nextUp() }), ["cam3"]),
  player("lecteur-fin", "La fin d'un épisode", ["end:play", "end:leave", "end:rate"], "cam3", () => ({
    ...episodeStage(), osdVisible: false, endScreen: buildEndScreen(nextUp(), demoItem("cam3"), t, { skin: demoSkin("cam"), rating: null }),
  })),
  player("lecteur-encore", "Vous regardez encore ?", ["stillwatching:continue", "stillwatching:pause"], "cosmos", () => ({
    ...filmStage(), osdVisible: false, stillWatching: buildStillWatching({ phase: "asking", remainingMs: 42_000, countdownMs: 60_000 }, t),
  })),
  player("lecteur-panne", "Le serveur ne répond plus", ["trouble:retry", "trouble:quality"], "sprite", () => ({
    ...filmStage(),
    osdVisible: false,
    troubleCovers: true,
    trouble: panelOf({
      t, phase: { kind: "waiting", cause: "media", since: 0 }, now: 0, position: 238, nextCheckAt: 4000, checking: false, stillDown: false,
      canLowerQuality: true, active: true,
    }),
  })),
];

const styles = StyleSheet.create({ stage: { flex: 1, backgroundColor: "#000" } });
