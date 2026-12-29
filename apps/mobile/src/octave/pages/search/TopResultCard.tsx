/** Octave mobile — le MEILLEUR résultat : grand, ouvert d'un appui, écouté de son bouton. Un titre illisible y est pâli et le dit. */
import { memo, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { rememberAlbumPreview, type TopResult } from "@tentacle-tv/shared/octave";
import { entityTarget } from "@tentacle-tv/shared/octave/mode";
import { Panel, Press, RoundButton, SkinProvider, Title, Txt } from "@/kit";
import { Origin } from "@/kit/navigation/Origin";
import { useOctaveNav } from "../env/nav";
import { useRowPlayability } from "../env/rowPlayability";
import { Artwork } from "../ui/Artwork";
import { useOpenWarmup } from "../ui/Cards";
import { artOf } from "../ui/rowArt";
import { useCoverFace } from "../ui/useCoverFace";

const names = (artists: readonly { name: string }[]) => artists.map((artist) => artist.name).join(", ");

const subjectOf = (top: TopResult) => (top.kind === "track" ? top.track : top.kind === "album" ? top.album : top.kind === "artist" ? top.artist : top.playlist);

function describe(top: TopResult) {
  switch (top.kind) {
    case "track": return { id: top.track.key, title: top.track.title, art: top.track.artworkUrl, kind: "search.kindTrack", by: names(top.track.artists), origin: null };
    case "album": return { id: top.album.key, title: top.album.title, art: top.album.artworkUrl, kind: "search.kindAlbum", by: names(top.album.artists), origin: `album:${entityTarget(top.album)}` };
    case "artist": return { id: top.artist.key, title: top.artist.name, art: top.artist.imageUrl, kind: "search.kindArtist", by: null, origin: `artist:${entityTarget(top.artist)}` };
    default: return { id: top.playlist.key, title: top.playlist.title, art: top.playlist.artworkUrl, kind: "search.kindPlaylist", by: top.playlist.owner, origin: null };
  }
}

const SIZE = 88;

export const TopResultCard = memo(function TopResultCard({ top, onPlay }: { top: TopResult; onPlay: () => void }) {
  const { t } = useTranslation("music");
  const nav = useOctaveNav();
  const warm = useOpenWarmup();
  const { id, title, art, kind, by, origin } = useMemo(() => describe(top), [top]);
  const face = useCoverFace(id, art);
  const locked = useRowPlayability(top.kind === "track" ? top.track : null).greyed && top.kind === "track";
  const round = top.kind === "artist";
  const open = () => {
    if (top.kind === "track") return onPlay();
    if (top.kind === "playlist") return nav.externalPlaylist(top.playlist.key);
    const entity = top.kind === "album" ? top.album : top.artist;
    const target = entityTarget(entity);
    if (target && !entity.jellyfinId) {
      if (top.kind === "album") rememberAlbumPreview(target, top.album);
      warm(top.kind, target);
    }
    return top.kind === "album" ? nav.album(top.album) : nav.artist(top.artist);
  };
  return (
    // Sa carte porte ses couleurs : son bouton de lecture aussi.
    <SkinProvider face={face}>
      <Press label={`${t("search.topResult")} : ${title}`} scale={0.98} onPress={open} style={st.card}>
        <Panel loose style={st.panel}>
          <View style={st.row}>
            <Origin id={origin} image={art} radius={round ? SIZE / 2 : 14} style={locked ? st.faded : undefined}>
              <Artwork url={art} art={artOf(subjectOf(top))} size={SIZE} round={round} radius={14} kind={round ? "artist" : "album"} />
            </Origin>
            <View style={st.words}>
              <Txt kind="note" tone="ink3" lines={1}>{[t(kind), by, locked ? t("unplayableTrack.badge") : null].filter(Boolean).join(" · ")}</Txt>
              <Title size="section" lines={2}>{title}</Title>
            </View>
            <RoundButton kind="action" icon="play-fill" label={t("search.playTop", { title })} onPress={onPlay} />
          </View>
        </Panel>
      </Press>
    </SkinProvider>
  );
});

const st = StyleSheet.create({
  card: { maxWidth: 640 },
  panel: { borderRadius: 24, paddingHorizontal: 14, paddingVertical: 14 },
  row: { flexDirection: "row", alignItems: "center", gap: 16 },
  words: { flex: 1, minWidth: 0, gap: 3 },
  faded: { opacity: 0.5 },
});
