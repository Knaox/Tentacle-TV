/**
 * Octave mobile — un album qui ne se LIT pas : pourquoi, et ce qu'on peut en faire quand même (aimer ses titres, les ajouter à une
 * playlist). Trouvé lisible à l'ouverture : sa page s'ouvre, comme pour tout album.
 */
import { useEffect } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { MusicAlbum, MusicTrack } from "@tentacle-tv/shared/music";
import { OptionRow, Spinner, Txt } from "@/kit";
import { Sheet, SheetBody } from "@/kit/shell";
import { openPlaylistChooser } from "../../gestures/chooserStore";
import { closeUnavailableAlbum, useUnavailableAlbum } from "../../gestures/unavailable";
import { isLiked, useTrackGestures } from "../../gestures/useTrackGestures";
import { useOctaveNav } from "../env/nav";
import { showNotice } from "../env/notices";
import { Artwork } from "../ui/Artwork";
import { SheetHead } from "../ui/SheetHead";
import { useLastValue } from "../ui/useLastValue";

const NO_TRACKS: readonly MusicTrack[] = [];

function Actions({ id }: { id: string }) {
  const { t } = useTranslation("music");
  const nav = useOctaveNav();
  const gestures = useTrackGestures();
  // La feuille a besoin de la RÉPONSE de l'extension (ses titres), jamais de ce que la carte montrait.
  const loaded = useCoreQuery({ domain: "octave", type: "extensionRows", call: "album", id });
  const album = loaded.data as MusicAlbum | null | undefined;
  const readable = !!album && album.unavailable == null;
  const tracks = album && !readable ? (album.tracks ?? NO_TRACKS) : NO_TRACKS;
  const toLike = tracks.filter((track) => gestures.canLike(track) && !isLiked(track));
  const addable = tracks.filter(gestures.canAddToPlaylist);
  useEffect(() => {
    if (!readable || !album) return;
    closeUnavailableAlbum();
    nav.album(album);
  }, [album, nav, readable]);
  const like = () => {
    for (const track of toLike) gestures.toggleLike(track, { quiet: true });
    closeUnavailableAlbum();
    showNotice("success", t("selection.liked", { count: toLike.length }));
  };
  const add = () => {
    closeUnavailableAlbum();
    openPlaylistChooser(addable);
  };
  const failed = loaded.status === "refused";
  // Introuvable, ou sans titre : rien à demander, on le dit.
  const lost = loaded.status === "ready" && !readable && tracks.length === 0;
  return (
    <>
      <Txt tone="ink2">{t("unavailableAlbum.body")}</Txt>
      {loaded.status === "loading" ? <View style={st.waiting} accessibilityLiveRegion="polite"><Spinner size={18} /><Txt kind="note" tone="ink2">{t("unavailableAlbum.loading")}</Txt></View> : null}
      {lost || failed ? <Txt kind="note" tone="ink2" accessibilityLiveRegion="polite" style={st.said}>{t(failed ? "unavailableAlbum.failed" : "unavailableAlbum.lost")}</Txt> : null}
      {failed ? <OptionRow icon="arrow_clockwise-bold" title={t("common.retry")} onPress={() => void loaded.reload()} /> : null}
      {toLike.length > 0 ? <OptionRow icon="heart-regular" title={t("unavailableAlbum.like")} onPress={like} /> : null}
      {addable.length > 0 ? <OptionRow icon="playlist-regular" title={t("unavailableAlbum.addToPlaylist")} onPress={add} /> : null}
    </>
  );
}

export function UnavailableAlbumSheet() {
  const { t } = useTranslation("music");
  const album = useUnavailableAlbum();
  const shown = useLastValue(album);
  const id = shown?.external?.id ?? null;
  return (
    <Sheet visible={album !== null && id !== null} onClose={closeUnavailableAlbum} label={t("unavailableAlbum.title")}>
      <SheetBody>
        {shown && id ? (
          <>
            <SheetHead art={<View style={st.faded}><Artwork url={shown.artworkUrl} size={60} radius={12} /></View>} title={t("unavailableAlbum.title")} note={`${shown.title} · ${shown.artists.map((artist) => artist.name).join(", ")}`} />
            <Actions key={id} id={id} />
          </>
        ) : null}
      </SheetBody>
    </Sheet>
  );
}

const st = StyleSheet.create({
  faded: { opacity: 0.5 },
  waiting: { flexDirection: "row", alignItems: "center", gap: 10, minHeight: 54 },
  said: { marginTop: 10 },
});
