/**
 * Octave mobile — une rangée de titre : pochette (ou numéro sur la page d'un album), titre, artistes, le titre EN COURS à la
 * couleur vive avec ses barres, le cœur, « ⋯ ». Toucher : lire depuis lui, la liste garde la suite. Appui maintenu ou « ⋯ » : sa
 * feuille. Glissée vers la droite : « Lire ensuite », et plus loin « Ajouter à la file », chacun avec son mot et sa couleur ; vers la
 * gauche : retirée, là où l'on peut, sinon à la fin de la file.
 * Son état (gardé, en route, ailleurs) est la marque unique (`TrackStateMark`) ; hors ligne et pas gardé : pâli et inerte. Un
 * titre qui ne se lit pas garde sa rangée : le toucher dit pourquoi. En mode « Modifier » (`editing`), elle est inerte.
 */
import { memo, useCallback, useMemo, type ReactNode } from "react";
import { StyleSheet, View, type AccessibilityActionEvent } from "react-native";
import { useTranslation } from "react-i18next";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { durationLabel } from "@tentacle-tv/shared/octave";
import { Icon, Press, SwipeRow, Txt } from "@/kit";
import { useSwipeRow } from "@/kit/motion";
import { haptic } from "@/utils/haptics";
import { useHeart } from "../../gestures/hearts";
import { announceUnavailableTrack } from "../../gestures/unavailable";
import { TrackStateMark } from "../../offline/TrackStateMark";
import { useKeptCover } from "../../offline/useKeptMusic";
import { useTrackPlayable } from "../../offline/useOfflineMusic";
import { openTrackSheet } from "../actions/trackSheetStore";
import { useTrackQueueGestures } from "../actions/useTrackQueueGestures";
import { useRowPlayability } from "../env/rowPlayability";
import { Artwork } from "./Artwork";
import { NowPlayingBars } from "./NowPlayingBars";
import { artOf } from "./rowArt";
import { TRACK_ROW_HEIGHT } from "./rowSize";

export { TRACK_ROW_HEIGHT } from "./rowSize";

export interface TrackRowProps {
  track: MusicTrack;
  index: number;
  list: readonly MusicTrack[];
  contextId: string | null;
  playing: boolean;
  onPlay: (index: number) => void;
  /** Le numéro de piste à la place de la pochette (page d'album) ; `byline` : l'artiste de l'album, qu'on ne redit pas. */
  numbered?: boolean;
  byline?: string;
  hide?: { album?: boolean; artist?: boolean };
  editing?: boolean;
  /** Retirer le titre de la liste : là seulement où on le peut. */
  onRemove?: (index: number) => void;
  /** Un titre SUGGÉRÉ par « Enrichir » : l'étincelle, et le mot devant les artistes. */
  suggested?: boolean;
  /** Des gestes à elle, avant le « ⋯ » (ceux d'une suggestion). */
  trailing?: ReactNode;
}

export const TrackRow = memo(function TrackRow(props: TrackRowProps) {
  const { track, index, list, contextId, hide, editing = false, onRemove } = props;
  const { t } = useTranslation("music");
  const { t: tl } = useTranslation("musicLists");
  const locked = useRowPlayability(track).greyed;
  const playable = useTrackPlayable(track.key) && !locked;
  const remove = useMemo(() => (editing || !onRemove ? undefined : () => onRemove(index)), [editing, index, onRemove]);
  const sheet = useCallback(() => openTrackSheet({ track, list, contextId, hide, remove }), [contextId, hide, list, remove, track]);
  const queue = useTrackQueueGestures(track, playable);
  const onA11yAction = useCallback((event: AccessibilityActionEvent) => {
    const { actionName } = event.nativeEvent;
    if (actionName === "playNext") queue?.playNext();
    else if (actionName === "addToQueue") queue?.enqueue();
    else if (actionName === "remove") remove?.();
  }, [queue, remove]);
  if (editing) return <View style={st.open} accessible accessibilityLabel={track.title}><Face {...props} locked={locked} /></View>;
  // Le balayage a toujours son équivalent au lecteur d'écran.
  const actions = [
    ...(queue ? [{ name: "playNext", label: t("track.playNext") }, { name: "addToQueue", label: t("track.addToQueue") }] : []),
    ...(remove ? [{ name: "remove", label: tl("swipe.remove") }] : []),
  ];
  return (
    <Swiped onNext={queue?.playNext} onQueue={queue?.enqueue} onRemove={remove}>
      <View style={[st.row, !playable && !locked && st.pale]} accessibilityActions={actions} onAccessibilityAction={onA11yAction}>
        <Open {...props} locked={locked} playable={playable} onSheet={sheet} />
        {props.trailing}
        <Press label={t("track.more", { title: track.title })} onPress={sheet} scale={0.9} hitSlop={6} style={st.more}><Icon name="dots_three-bold" size={20} tone="ink3" /></Press>
      </View>
    </Swiped>
  );
});

function Swiped({ onNext, onQueue, onRemove, children }: { onNext?: () => void; onQueue?: () => void; onRemove?: () => void; children: ReactNode }) {
  const { t } = useTranslation("music");
  const { t: tl } = useTranslation("musicLists");
  const swipe = useSwipeRow({ onRight: onNext, onRightFar: onQueue, onLeft: onRemove ?? onQueue, removesLeft: onRemove !== undefined });
  const queue = tl("swipe.queue");
  return (
    <SwipeRow
      swipe={swipe} leftIcon="list_plus-regular" leftWord={t("track.playNext")} leftFar={{ icon: "queue-regular", word: queue }}
      rightIcon={onRemove ? "trash-regular" : "queue-regular"} rightWord={onRemove ? tl("swipe.remove") : queue} rightKeeps={!onRemove}
    >
      {children}
    </SwipeRow>
  );
}

interface OpenProps extends TrackRowProps { locked: boolean; playable: boolean; onSheet: () => void }

function Open({ locked, playable, onSheet, ...props }: OpenProps) {
  const { track, index, onPlay, playing, suggested } = props;
  const { t } = useTranslation("music");
  const artists = artistsOf(track);
  const press = useCallback(() => (locked ? announceUnavailableTrack(track) : onPlay(index)), [index, locked, onPlay, track]);
  const hold = useCallback(() => { haptic("longPress"); onSheet(); }, [onSheet]);
  return (
    <Press
      onPress={press} onLongPress={hold} holdLabel={t("track.more", { title: track.title })} disabled={!playable && !locked} pales={false} scale={0.985}
      label={locked ? t("unplayableTrack.rowLabel", { title: track.title }) : t("track.play", { title: track.title })}
      hint={suggested ? `${t("suggestions.badge")}, ${artists}` : artists} state={{ selected: playing }} style={st.open}
    >
      <Face {...props} locked={locked} />
    </Press>
  );
}

const artistsOf = (track: MusicTrack) => track.artists.map((artist) => artist.name).join(", ");

const Face = memo(function Face({ track, index, numbered, byline, playing, locked, suggested }: TrackRowProps & { locked: boolean }) {
  const { t } = useTranslation("music");
  const liked = useHeart(track.key, track.favorite);
  const cover = useKeptCover(track.key);
  const artists = artistsOf(track);
  // Sur la page d'un album, l'artiste ne se redit que s'il change ; la durée, elle, s'y lit.
  const said = numbered ? [artists === byline ? null : artists, track.durationMs ? durationLabel(track.durationMs) : null] : [suggested ? t("suggestions.badge") : null, artists];
  const note = [...said, locked ? t("unplayableTrack.badge") : null].filter(Boolean).join(" · ");
  return (
    <>
      {numbered ? (
        <View style={st.number}>{playing ? <NowPlayingBars /> : <Txt kind="note" tone="ink3" center maxFontSizeMultiplier={1.1}>{String(track.trackNumber ?? index + 1)}</Txt>}</View>
      ) : (
        <View style={locked ? st.locked : null}>
          <Artwork url={track.artworkUrl} art={artOf(track)} localUrl={cover} size={46} />
          {playing ? <View style={st.over}><NowPlayingBars color="#ffffff" /></View> : null}
        </View>
      )}
      <View style={st.words}>
        <Txt kind="row" tone={playing ? "key" : locked ? "ink2" : "ink"} lines={1}>{track.title}</Txt>
        <View style={st.note}>
          <TrackStateMark track={track} unavailable={locked} />
          {liked ? <Icon name="heart-fill" size={12} tone="key" /> : null}
          {suggested ? <Icon name="sparkle-fill" size={12} tone="key" /> : null}
          <Txt kind="cardNote" tone="ink3" lines={1} style={st.said}>{note}</Txt>
        </View>
      </View>
    </>
  );
});

const st = StyleSheet.create({
  row: { height: TRACK_ROW_HEIGHT, flexDirection: "row", alignItems: "center", gap: 2 },
  open: { flex: 1, height: TRACK_ROW_HEIGHT, flexDirection: "row", alignItems: "center", gap: 13 },
  pale: { opacity: 0.42 },
  locked: { opacity: 0.45 },
  number: { width: 24, alignItems: "center" },
  over: { ...StyleSheet.absoluteFillObject, alignItems: "center", justifyContent: "center", borderRadius: 9, backgroundColor: "rgba(0, 0, 0, 0.46)" },
  words: { flex: 1, minWidth: 0, gap: 2 },
  note: { flexDirection: "row", alignItems: "center", gap: 5 },
  said: { flexShrink: 1 },
  more: { width: 44, height: 44, marginRight: -12, alignItems: "center", justifyContent: "center" },
});
