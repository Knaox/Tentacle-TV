/**
 * Octave mobile — un titre qui ne se lit pas : pourquoi, en mots simples, et l'ajouter à une playlist ou l'aimer quand même. Le
 * moteur dit la raison et ce qui reste possible (`octave.trackPlayability`). Rien ne se lance, l'écoute en cours continue.
 */
import { useEffect, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { UnplayableNotice } from "@tentacle-tv/core/generated/octave/UnplayableNotice";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { OptionRow, Txt } from "@/kit";
import { Sheet, SheetBody } from "@/kit/shell";
import { openPlaylistChooser } from "../../gestures/chooserStore";
import { octaveAsk } from "../../gestures/octaveAsk";
import { onUnavailableTrack } from "../../gestures/unavailable";
import { isLiked, useTrackGestures, type TrackGestures } from "../../gestures/useTrackGestures";
import { showNotice } from "../env/notices";
import { Artwork } from "../ui/Artwork";
import { SheetHead } from "../ui/SheetHead";
import { useLastValue } from "../ui/useLastValue";

interface Unplayable { track: MusicTrack; notice: UnplayableNotice }

/** Rien d'une file ici : la question ne porte que sur ce titre. */
const ALONE = { uidSeq: 0, reviveSeq: 0, learned: [], kept: [] };

async function noticeOf(track: MusicTrack, gestures: TrackGestures): Promise<UnplayableNotice | null> {
  const actions = { canLike: gestures.canLike(track), canAddToPlaylist: gestures.canAddToPlaylist(track), liked: isLiked(track) };
  return (await octaveAsk({ type: "trackPlayability", track: { ...track }, actions, env: ALONE }))?.notice ?? null;
}

function Actions({ unplayable: { track, notice }, gestures, onClose }: { unplayable: Unplayable; gestures: TrackGestures; onClose: () => void }) {
  const { t } = useTranslation("music");
  const add = () => {
    onClose();
    openPlaylistChooser(track);
  };
  const like = () => {
    gestures.toggleLike(track, { quiet: true });
    onClose();
    showNotice("success", t("unplayableTrack.liked"));
  };
  return (
    <>
      <Txt tone="ink2" style={st.why}>{[t(notice.reasonKey), notice.keepKey ? t(notice.keepKey) : null].filter(Boolean).join(" ")}</Txt>
      {notice.gestures.map((gesture) => (gesture === "addToPlaylist"
        ? <OptionRow key={gesture} icon="playlist-regular" title={t("unplayableTrack.addToPlaylist")} onPress={add} />
        : <OptionRow key={gesture} icon="heart-regular" title={t("unplayableTrack.like")} onPress={like} />))}
      {notice.liked ? <OptionRow icon="heart-fill" title={t("unplayableTrack.liked")} onPress={onClose} /> : null}
    </>
  );
}

export function UnplayableTrackSheet() {
  const { t } = useTranslation("music");
  const [unplayable, setUnplayable] = useState<Unplayable | null>(null);
  const shown = useLastValue(unplayable);
  const gestures = useTrackGestures();
  const latest = useRef(gestures);
  latest.current = gestures;
  // Tout geste de lecture sur un titre illisible (rangée, file, lecteur) ouvre cette feuille.
  useEffect(() => onUnavailableTrack((track) => {
    if (track) void noticeOf(track, latest.current).then((notice) => notice && setUnplayable({ track, notice }));
  }), []);
  const close = () => setUnplayable(null);
  return (
    <Sheet visible={unplayable !== null} onClose={close} label={t("unplayableTrack.title")}>
      <SheetBody>
        {shown ? (
          <>
            <SheetHead art={<View style={st.faded}><Artwork url={shown.track.artworkUrl} size={60} radius={12} /></View>} title={t("unplayableTrack.title")} note={`${shown.track.title} · ${shown.track.artists.map((artist) => artist.name).join(", ")}`} />
            <Actions unplayable={shown} gestures={gestures} onClose={close} />
          </>
        ) : null}
      </SheetBody>
    </Sheet>
  );
}

const st = StyleSheet.create({ faded: { opacity: 0.5 }, why: { marginBottom: 8 } });
