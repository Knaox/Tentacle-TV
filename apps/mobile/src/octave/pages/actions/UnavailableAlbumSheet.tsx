/**
 * Octave mobile — un album qui ne se LIT pas : pourquoi, et ce qu'on peut en faire quand même (aimer ses titres, les ajouter à une
 * playlist). Trouvé lisible à l'ouverture : sa page s'ouvre, comme pour tout album.
 */
import { useEffect, useSyncExternalStore } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { closeUnavailableAlbum, likeOverrideOf, openPlaylistChooserForMany, subscribeUnavailableAlbum, unavailableAlbumSnapshot, useMusicAlbumEntity } from "@tentacle-tv/api-client";
import { unavailableAlbumPhase, unavailableAlbumTracks } from "@tentacle-tv/shared/octave";
import { entityTarget } from "@tentacle-tv/shared/octave/mode";
import { OptionRow, Spinner, Txt } from "@/kit";
import { Sheet, SheetBody } from "@/kit/shell";
import { useOctaveNav } from "../env/nav";
import { showNotice } from "../env/notices";
import { useOctavePagesProvider } from "../env/pagesEnv";
import { useMobileTrackActions } from "../env/useMobileActionsUi";
import { Artwork } from "../ui/Artwork";
import { SheetHead } from "../ui/SheetHead";
import { useLastValue } from "../ui/useLastValue";

function Actions({ target }: { target: string }) {
  const { t } = useTranslation("music");
  const nav = useOctaveNav();
  const actions = useMobileTrackActions();
  // Sans aperçu : la feuille a besoin de la RÉPONSE (ses titres), jamais de ce que la carte montrait.
  const loaded = useMusicAlbumEntity(useOctavePagesProvider(), target);
  const { data } = loaded;
  const phase = unavailableAlbumPhase(loaded);
  const tracks = unavailableAlbumTracks(phase, data);
  const toLike = tracks.filter((track) => actions.canLike(track) && !(likeOverrideOf(track.key) ?? track.favorite));
  const addable = tracks.filter(actions.canAddToPlaylist);
  useEffect(() => {
    if (phase !== "playable" || !data) return;
    closeUnavailableAlbum();
    nav.album(data);
  }, [data, nav, phase]);
  const like = () => {
    for (const track of toLike) actions.toggleLike(track, { quiet: true });
    closeUnavailableAlbum();
    showNotice("success", t("selection.liked", { count: toLike.length }));
  };
  const add = () => {
    closeUnavailableAlbum();
    openPlaylistChooserForMany(addable);
  };
  return (
    <>
      <Txt tone="ink2">{t("unavailableAlbum.body")}</Txt>
      {phase === "loading" ? <View style={st.waiting} accessibilityLiveRegion="polite"><Spinner size={18} /><Txt kind="note" tone="ink2">{t("unavailableAlbum.loading")}</Txt></View> : null}
      {phase === "lost" || phase === "failed" ? <Txt kind="note" tone="ink2" accessibilityLiveRegion="polite" style={st.said}>{t(`unavailableAlbum.${phase}`)}</Txt> : null}
      {phase === "failed" ? <OptionRow icon="arrow_clockwise-bold" title={t("common.retry")} onPress={() => void loaded.refetch()} /> : null}
      {phase === "ready" && toLike.length > 0 ? <OptionRow icon="heart-regular" title={t("unavailableAlbum.like")} onPress={like} /> : null}
      {phase === "ready" && addable.length > 0 ? <OptionRow icon="playlist-regular" title={t("unavailableAlbum.addToPlaylist")} onPress={add} /> : null}
    </>
  );
}

export function UnavailableAlbumSheet() {
  const { t } = useTranslation("music");
  const album = useSyncExternalStore(subscribeUnavailableAlbum, unavailableAlbumSnapshot, unavailableAlbumSnapshot);
  const shown = useLastValue(album);
  const target = shown ? entityTarget(shown) : null;
  return (
    <Sheet visible={album !== null && target !== null} onClose={closeUnavailableAlbum} label={t("unavailableAlbum.title")}>
      <SheetBody>
        {shown && target ? (
          <>
            <SheetHead art={<View style={st.faded}><Artwork url={shown.artworkUrl} size={60} radius={12} /></View>} title={t("unavailableAlbum.title")} note={`${shown.title} · ${shown.artists.map((artist) => artist.name).join(", ")}`} />
            <Actions key={target} target={target} />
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
