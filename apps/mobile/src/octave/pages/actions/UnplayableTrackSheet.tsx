/**
 * Octave mobile — un titre qui ne se lit pas (`unplayableNotice` : les mots et les gestes du bureau) : pourquoi, en mots simples, et
 * l'ajouter à une playlist ou l'aimer quand même. Rien ne se lance, l'écoute en cours continue.
 */
import { useEffect, useSyncExternalStore } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { likeOverrideOf, openPlaylistChooser } from "@tentacle-tv/api-client";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { onUnavailableTrack, unplayableNotice } from "@tentacle-tv/shared/octave";
import { OptionRow, Txt } from "@/kit";
import { Sheet, SheetBody } from "@/kit/shell";
import { showNotice } from "../env/notices";
import { useMobileTrackActions } from "../env/useMobileActionsUi";
import { Artwork } from "../ui/Artwork";
import { SheetHead } from "../ui/SheetHead";
import { useLastValue } from "../ui/useLastValue";

let current: MusicTrack | null = null;
const listeners = new Set<() => void>();
const show = (track: MusicTrack | null) => {
  current = track;
  listeners.forEach((listener) => listener());
};
const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
};
const read = () => current;
const close = () => show(null);

function Actions({ track }: { track: MusicTrack }) {
  const { t } = useTranslation("music");
  const actions = useMobileTrackActions();
  const liked = likeOverrideOf(track.key) ?? track.favorite;
  const notice = unplayableNotice(track, { canLike: actions.canLike(track), canAddToPlaylist: actions.canAddToPlaylist(track), liked });
  const add = () => {
    close();
    openPlaylistChooser(track);
  };
  const like = () => {
    actions.toggleLike(track, { quiet: true });
    close();
    showNotice("success", t("unplayableTrack.liked"));
  };
  return (
    <>
      <Txt tone="ink2" style={st.why}>{[t(notice.reasonKey), notice.keepKey ? t(notice.keepKey) : null].filter(Boolean).join(" ")}</Txt>
      {notice.gestures.map((gesture) => (gesture === "addToPlaylist"
        ? <OptionRow key={gesture} icon="playlist-regular" title={t("unplayableTrack.addToPlaylist")} onPress={add} />
        : <OptionRow key={gesture} icon="heart-regular" title={t("unplayableTrack.like")} onPress={like} />))}
      {notice.liked ? <OptionRow icon="heart-fill" title={t("unplayableTrack.liked")} onPress={close} /> : null}
    </>
  );
}

export function UnplayableTrackSheet() {
  const { t } = useTranslation("music");
  const track = useSyncExternalStore(subscribe, read, read);
  const shown = useLastValue(track);
  // Tout geste de lecture sur un titre illisible (rangée, file, lecteur) ouvre cette feuille.
  useEffect(() => onUnavailableTrack((touched) => (touched ? show(touched) : undefined)), []);
  return (
    <Sheet visible={track !== null} onClose={close} label={t("unplayableTrack.title")}>
      <SheetBody>
        {shown ? (
          <>
            <SheetHead art={<View style={st.faded}><Artwork url={shown.artworkUrl} size={60} radius={12} /></View>} title={t("unplayableTrack.title")} note={`${shown.title} · ${shown.artists.map((artist) => artist.name).join(", ")}`} />
            <Actions track={shown} />
          </>
        ) : null}
      </SheetBody>
    </Sheet>
  );
}

const st = StyleSheet.create({ faded: { opacity: 0.5 }, why: { marginBottom: 8 } });
