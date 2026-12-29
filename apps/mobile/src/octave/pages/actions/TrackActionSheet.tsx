/**
 * Octave mobile — la FEUILLE d'un titre (« ⋯ », appui maintenu) : lire, lire ensuite, à la file, dans une playlist, hors ligne, aimer,
 * voir l'album, voir l'artiste. Aux couleurs de sa pochette. Un geste impossible ne se propose pas ; elle se ferme AVANT d'aller
 * ailleurs.
 */
import { useTranslation } from "react-i18next";
import { entityTarget } from "@tentacle-tv/shared/octave/mode";
import { OptionRow, type IconName } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { openPlaylistChooser } from "../../gestures/chooserStore";
import { useHeart } from "../../gestures/hearts";
import { useTrackGestures } from "../../gestures/useTrackGestures";
import { useKeptCover } from "../../offline/useKeptMusic";
import { useOctaveNav } from "../env/nav";
import { usePagesPlayer } from "../env/pagesPlayer";
import { playFrom } from "../env/playFrom";
import { Artwork } from "../ui/Artwork";
import { SheetHead } from "../ui/SheetHead";
import { useCoverFace } from "../ui/useCoverFace";
import { useLastValue } from "../ui/useLastValue";
import { enqueueWithNotice, playNextWithNotice } from "./queueNotice";
import { trackSheetActions, type TrackSheetActionId } from "./trackSheetActions";
import { closeTrackSheet, useTrackSheet, type TrackSheetRequest } from "./trackSheetStore";
import { useTrackKeep } from "./useTrackKeep";

interface Line { icon: IconName; title: string; danger?: boolean; run: () => void }

function Actions({ request }: { request: TrackSheetRequest }) {
  const { t } = useTranslation("music");
  const { t: tKept } = useTranslation("musicOffline");
  const { t: tLists } = useTranslation("musicLists");
  const player = usePagesPlayer();
  const actions = useTrackGestures();
  const nav = useOctaveNav();
  const { track, list, contextId, hide, remove } = request;
  const liked = useHeart(track.key, track.favorite);
  const cover = useKeptCover(track.key);
  const keep = useTrackKeep(track);
  const albumTarget = track.album ? entityTarget(track.album) : null;
  const artistTarget = track.artists.map(entityTarget).find((target) => target !== null) ?? null;
  const index = Math.max(0, list.findIndex((one) => one.key === track.key));
  const lines: Record<TrackSheetActionId, Line> = {
    removeFromPlaylist: { icon: "minus_circle-regular", title: t("playlist.remove"), danger: true, run: () => remove?.() },
    play: { icon: "play-fill", title: t("common.playAll"), run: () => playFrom(player, list.length ? list : [track], index, contextId) },
    playNext: { icon: "list_plus-regular", title: t("track.playNext"), run: () => player && playNextWithNotice(player, track, tLists) },
    addToQueue: { icon: "queue-regular", title: t("track.addToQueue"), run: () => player && enqueueWithNotice(player, track, tLists) },
    addToPlaylist: { icon: "playlist-regular", title: t("playlist.addTo"), run: () => openPlaylistChooser(track) },
    keep: { icon: "arrow_line_down-regular", title: tKept("keep"), run: keep.run },
    removeKept: { icon: "check_circle-regular", title: tKept("remove"), run: keep.run },
    like: { icon: liked ? "heart-fill" : "heart-regular", title: t(liked ? "track.unlike" : "track.like"), run: () => actions.toggleLike(track) },
    goToAlbum: { icon: "vinyl_record-regular", title: t("track.goToAlbum"), run: () => albumTarget && nav.albumTarget(albumTarget) },
    goToArtist: { icon: "user-regular", title: t("track.goToArtist"), run: () => artistTarget && nav.artistTarget(artistTarget) },
  };
  const shown = trackSheetActions({
    hasPlayer: !!player, canAddToPlaylist: actions.canAddToPlaylist(track), canLike: actions.canLike(track), keep: keep.state,
    albumTarget, artistTarget, hide, canRemoveFromPlaylist: !!remove,
  });
  return (
    <SheetScroll>
      <SheetHead art={<Artwork url={track.artworkUrl} localUrl={cover} size={60} radius={12} />} title={track.title} note={[track.artists.map((artist) => artist.name).join(", "), track.album?.title].filter(Boolean).join(" · ")} />
      {shown.map((id) => {
        const { icon, title, danger, run } = lines[id];
        return <OptionRow key={id} icon={icon} title={title} danger={danger} onPress={() => { closeTrackSheet(); run(); }} />;
      })}
    </SheetScroll>
  );
}

export function TrackActionSheet() {
  const request = useTrackSheet();
  const shown = useLastValue(request);
  const face = useCoverFace(shown?.track.key ?? null, shown?.track.artworkUrl);
  return <Sheet visible={request !== null} onClose={closeTrackSheet} face={face} label={shown?.track.title}>{shown ? <Actions request={shown} /> : null}</Sheet>;
}
