/** Octave mobile — le MEILLEUR résultat : grand, ouvert d'un appui, écouté de son bouton. Un titre illisible y est pâli et le dit. */
import { memo, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Panel, Press, RoundButton, SkinProvider, Title, Txt } from "@/kit";
import { Origin } from "@/kit/navigation/Origin";
import { rememberAlbumPreview } from "../env/albumPreviews";
import { useOctaveNav } from "../env/nav";
import { useRowPlayability } from "../env/rowPlayability";
import { Artwork } from "../ui/Artwork";
import { useOpenWarmup } from "../ui/Cards";
import { artOf } from "../ui/rowArt";
import { useCoverFace } from "../ui/useCoverFace";
import type { SearchTop } from "./searchPage";

const names = (artists: readonly { name: string }[]) => artists.map((artist) => artist.name).join(", ");

function describe({ kind, item, target }: SearchTop) {
  switch (kind) {
    case "track": return { id: item.key, title: item.title, art: item.artworkUrl, says: "search.kindTrack", by: names(item.artists), origin: null } as const;
    case "album": return { id: item.key, title: item.title, art: item.artworkUrl, says: "search.kindAlbum", by: names(item.artists), origin: `album:${target}` } as const;
    case "artist": return { id: item.key, title: item.name, art: item.imageUrl, says: "search.kindArtist", by: null, origin: `artist:${target}` } as const;
    default: return { id: item.key, title: item.title, art: item.artworkUrl, says: "search.kindPlaylist", by: item.owner, origin: null } as const;
  }
}

const SIZE = 88;

export const TopResultCard = memo(function TopResultCard({ top, onPlay }: { top: SearchTop; onPlay: () => void }) {
  const { t } = useTranslation("music");
  const nav = useOctaveNav();
  const warm = useOpenWarmup();
  const { id, title, art, says, by, origin } = useMemo(() => describe(top), [top]);
  const face = useCoverFace(id, art);
  const locked = useRowPlayability(top.kind === "track" ? top.item : null).greyed && top.kind === "track";
  const round = top.kind === "artist";
  const open = () => {
    if (top.kind === "track") return onPlay();
    if (top.kind === "playlist") return nav.externalPlaylist(top.item.key);
    const { target } = top;
    if (!target) return;
    if (!top.item.jellyfinId) {
      if (top.kind === "album") rememberAlbumPreview(target, top.item);
      warm(top.kind, target);
    }
    return top.kind === "album" ? nav.albumTarget(target) : nav.artistTarget(target);
  };
  return (
    // Sa carte porte ses couleurs : son bouton de lecture aussi.
    <SkinProvider face={face}>
      <Press label={`${t("search.topResult")} : ${title}`} scale={0.98} onPress={open} style={st.card}>
        <Panel loose style={st.panel}>
          <View style={st.row}>
            <Origin id={origin} image={art} radius={round ? SIZE / 2 : 14} style={locked ? st.faded : undefined}>
              <Artwork url={art} art={artOf(top.item)} size={SIZE} round={round} radius={14} kind={round ? "artist" : "album"} />
            </Origin>
            <View style={st.words}>
              <Txt kind="note" tone="ink3" lines={1}>{[t(says), by, locked ? t("unplayableTrack.badge") : null].filter(Boolean).join(" · ")}</Txt>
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
