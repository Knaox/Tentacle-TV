import { StyleSheet, View } from "react-native";
import type { MediaItem, MediaStream } from "@tentacle-tv/shared";
import { PageBody } from "../../../src/redesign/motion/PageBody";
import { PlayerChromeView, type PlayerChromeViewProps } from "../../../src/redesign/screens/player/PlayerChromeView";
import { scrubSay, seekFlashLabel } from "../../../src/redesign/screens/player/playerLabels";
import { TrailerView } from "../../../src/redesign/screens/trailer/TrailerView";
import { formatTrackLabel } from "../../../src/utils/playerHelpers";
import { buildEndScreen, buildPlayerMedia, buildUpNext } from "../../../src/redesignWiring/player/playerChromeModels";
import { buildTracksPanel } from "../../../src/redesignWiring/player/playerPanelModels";
import { DEMO, demoSkin } from "../data/demo/demoData";
import { playerLabels, t } from "../data/playerModels";
import type { BenchScene } from "./types";

/**
 * Le lecteur face au pire : une image toute blanche, des titres
 * interminables, trois heures de film, ce que Jellyfin ne connaît pas (ni
 * image, ni numéro, ni durée), quarante pistes. Tout est posé à la main.
 */

const HOUR = 3600;
const LONG_FILM = "Docteur Folamour ou : comment j’ai appris à ne plus m’en faire et à aimer la bombe";
const LONG_SERIES = "Le Voyage extraordinaire de Séraphima dans les plaines oubliées du bout du monde";
const LONG_EPISODE = "Celui où tout le monde découvre enfin ce que cachait la porte du grenier, deuxième partie";
const OVERVIEW = "Alors que l’hiver s’installe pour de bon, la troupe doit choisir entre la route du nord, longue et sûre, et le col, que personne n’a franchi depuis vingt ans. ".repeat(4);

const film = (over: Partial<MediaItem> = {}) => ({ Id: "dur-film", Type: "Movie", Name: LONG_FILM, ...over }) as MediaItem;
const episode = (over: Partial<MediaItem> = {}) =>
  ({ Id: "dur-ep", Type: "Episode", Name: LONG_EPISODE, SeriesName: LONG_SERIES, SeriesId: "dur", ParentIndexNumber: 12, IndexNumber: 104, Overview: OVERVIEW, ...over }) as MediaItem;

const TRANSPORT = { hasPrevious: false, hasNext: false, hasEpisodes: false, seekBackSeconds: 10, seekForwardSeconds: 30 };

const stage = (over: Partial<PlayerChromeViewProps> = {}): PlayerChromeViewProps => ({
  media: buildPlayerMedia(film(), undefined, t),
  labels: playerLabels(),
  phase: { kind: "playing" },
  timeline: { position: 1.2 * HOUR, duration: 3.4 * HOUR, buffered: 1.25 * HOUR },
  transport: TRANSPORT,
  paused: false,
  osdVisible: true,
  ...over,
});

const series = (over: Partial<PlayerChromeViewProps> = {}) =>
  stage({ media: buildPlayerMedia(episode(), undefined, t), transport: { ...TRANSPORT, hasPrevious: true, hasNext: true, hasEpisodes: true }, ...over });

const nextUp = (over: Partial<MediaItem> = {}) => buildUpNext({ next: episode(over), countdownSeconds: 10, autoPlay: true, t });

/** Quarante pistes, dont des jumelles que seul le fichier distingue. */
const LANGUAGES = ["fre", "fre", "eng", "jpn", "ger", "spa", "ita", "por", "rus", "kor", "und", "xyz"];
const track = (type: "Audio" | "Subtitle") => (Language: string, i: number) => {
  const stream = {
    Type: type, Index: i + (type === "Audio" ? 1 : 100), Language, Codec: type === "Audio" ? (i % 2 ? "ac3" : "dts") : "subrip", Channels: i % 3 ? 6 : 2,
    IsDefault: i === 0, IsForced: type === "Subtitle" && i === 1, DisplayTitle: `${Language} - ${i % 2 ? "Dolby Digital" : "DTS-HD MA"} - Piste ${i + 1}`,
  } as MediaStream;
  return { index: stream.Index, label: formatTrackLabel(stream), stream };
};
const AUDIO = LANGUAGES.map(track("Audio"));
const SUBTITLES = [...LANGUAGES, ...LANGUAGES].map(track("Subtitle"));

function Hard({ white, ...props }: PlayerChromeViewProps & { white?: boolean }) {
  return (
    <View style={styles.root}>
      <PageBody>
        <View style={[StyleSheet.absoluteFill, white ? styles.white : styles.grey]} />
      </PageBody>
      <PlayerChromeView {...props} />
    </View>
  );
}

const scene = (id: string, label: string, focusKeys: string[], props: () => PlayerChromeViewProps & { white?: boolean }): BenchScene => ({
  id: `lecteur-dur/${id}`, group: "Lecteur, au pire", label, focusKeys, settleMs: 1200, render: () => <Hard {...props()} />,
});

export const PLAYER_HARD_SCENES: BenchScene[] = [
  scene("blanc-film", "Image blanche · film au titre interminable, trois heures", ["player:playpause", "player:scrub"], () => ({ white: true, ...stage() })),
  scene("blanc-episode", "Image blanche · épisode 104, série et épisode interminables", ["player:episodes"], () => ({ white: true, ...series() })),
  scene("blanc-avance", "Image blanche · l'avance, sans vignette, au tout début", [], () => ({
    white: true, ...stage({ scrub: { target: 40, say: scrubSay(t, { outcome: "return", remaining: 15 }, 1.2 * HOUR) } }),
  })),
  scene("blanc-saut", "Image blanche · un saut, habillage caché", [], () => ({ white: true, ...stage({ osdVisible: false, seekFlash: { label: seekFlashLabel(t, 120) } }) })),
  scene("blanc-suivant", "Image blanche · « À suivre », titre interminable, sans image", ["upnext:play"], () => ({ white: true, ...series({ osdVisible: false, upNext: nextUp() }) })),
  scene("sans-duree", "Durée inconnue, rien d'autre que l'image", ["player:playpause"], () => stage({ media: { title: "Flux" }, timeline: { position: 62, duration: 0, buffered: 0 } })),
  scene("ouverture", "Ouverture · titre interminable, sans image", ["loading:back"], () => series({ phase: { kind: "starting", hint: t("player:transcodeSlowHint") } })),
  scene("echec", "Ouverture ratée · « Réessayer » et « Retour »", ["loading:retry", "loading:back"], () => series({ phase: { kind: "failed", message: t("player:loadFailed") } })),
  scene("fin", "Fin d'un épisode · titre et résumé interminables, sans image, déjà noté", ["end:play", "end:rate"], () => series({
    osdVisible: false, endScreen: buildEndScreen(nextUp(), episode(), t, { skin: demoSkin("cam"), rating: 7 }),
  })),
  scene("fin-nue", "Fin d'un épisode · sans numéro, sans résumé, rien à noter", ["end:play", "end:leave"], () => {
    const bare = { Name: "Hors-série", ParentIndexNumber: undefined, IndexNumber: undefined, Overview: undefined };
    return series({ osdVisible: false, endScreen: buildEndScreen(nextUp(bare), episode(bare), t, { skin: demoSkin("cam"), rating: undefined }) });
  }),
  scene("pistes", "Quarante pistes, dont des jumelles", ["tracks:audio:1", "tracks:subtitle:123"], () => stage({
    panel: { kind: "tracks", tracks: buildTracksPanel({ audio: AUDIO, subtitles: SUBTITLES, audioIndex: 1, subtitleIndex: -1, t, locale: "fr-FR" }) },
  })),
  {
    id: "lecteur-dur/bande-annonce", group: "Lecteur, au pire", label: "Bande-annonce · titre interminable, sans image, sans rien à choisir", focusKeys: ["trailer:playpause", "trailer:close"], settleMs: 1200,
    render: () => <TrailerView state="playing" title={LONG_FILM} kicker={LONG_EPISODE} timeline={{ position: 10, duration: 148, buffered: 40 }} />,
  },
  {
    id: "lecteur-dur/bande-annonce-indisponible", group: "Lecteur, au pire", label: "Bande-annonce indisponible", focusKeys: ["trailer:close"], settleMs: 1200,
    render: () => <TrailerView state="unavailable" title="Tears of Steel" backdropUri={DEMO.image("tos", "Backdrop")} />,
  },
];

const styles = StyleSheet.create({
  root: { flex: 1, backgroundColor: "#000" },
  white: { backgroundColor: "#fff" },
  grey: { backgroundColor: "#3b3f46" },
});
