/** Octave mobile — un album de la bibliothèque (ou une sortie importée) vers une playlist : le chercher, le choisir, l'ajouter. */
import { memo, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { OctaveImportAlbums } from "@tentacle-tv/core/generated/octave/OctaveImportAlbums";
import type { MusicAlbum } from "@tentacle-tv/shared/music";
import { Button, Caption, Field, Icon, Press, Txt } from "@/kit";
import { useDebouncedValue } from "@/hooks/useDebouncedValue";
import { haptic } from "@/utils/haptics";
import { Artwork } from "../../../pages/ui/Artwork";
import { artOf, rowsOf } from "../../../pages/ui/rowArt";

/** La frappe arrêtée, une question part. */
const TYPED_MS = 120;
const NOTHING: OctaveImportAlbums = { library: [], imported: [] };

const AlbumRow = memo(function AlbumRow({ album, selected, onSelect }: { album: MusicAlbum; selected: boolean; onSelect: (album: MusicAlbum) => void }) {
  const { t } = useTranslation("musicImport");
  const note = [album.artists.map((artist) => artist.name).join(", "), album.year, album.trackCount ? t("albumTracks", { count: album.trackCount }) : null].filter(Boolean).join(" · ");
  return (
    <Press role="radio" state={{ checked: selected }} label={`${album.title}, ${note}`} scale={0.985} onPress={() => { haptic("select"); onSelect(album); }} style={st.row}>
      <Artwork url={album.artworkUrl} art={artOf(album)} size={48} />
      <View style={st.words}>
        <Txt kind="row" tone={selected ? "key" : "ink"} lines={1}>{album.title}</Txt>
        <Txt kind="cardNote" tone="ink3" lines={1}>{note}</Txt>
      </View>
      {selected ? <Icon name="check-bold" size={16} tone="key" /> : null}
    </Press>
  );
});

function Group({ label, albums, chosen, onSelect }: { label?: string; albums: readonly MusicAlbum[]; chosen: string | null; onSelect: (album: MusicAlbum) => void }) {
  if (albums.length === 0) return null;
  return (
    <View accessibilityRole="radiogroup">
      {label ? <Caption>{label}</Caption> : null}
      {albums.map((album) => <AlbumRow key={album.key} album={album} selected={chosen === album.key} onSelect={onSelect} />)}
    </View>
  );
}

export function AlbumChoice({ into, onStart }: { into: boolean; onStart: (album: MusicAlbum) => void }) {
  const { t } = useTranslation("musicImport");
  const [text, setText] = useState("");
  const [chosen, setChosen] = useState<MusicAlbum | null>(null);
  const typed = text.trim();
  const idle = typed.length === 0;
  const settled = useDebouncedValue(typed, TYPED_MS);
  const asked = useCoreQuery({ domain: "octave", type: "importAlbums", q: idle ? "" : settled });
  // Entre deux lettres, la réponse d'avant reste montrée ; jamais une liste vide.
  const last = useRef(NOTHING);
  if (asked.data) last.current = asked.data;
  const library = rowsOf<MusicAlbum>(last.current.library);
  const imported = rowsOf<MusicAlbum>(last.current.imported);
  const none = !idle && settled === typed && asked.status !== "loading" && library.length === 0 && imported.length === 0;
  return (
    <>
      <Txt tone="ink2">{t("albumIntro")}</Txt>
      <Field label={t("albumSearch")} value={text} onChange={setText} autoCorrect={false} returnKeyType="search" placeholder={t("albumPlaceholder")} />
      {/* L'action AVANT la liste : elle reste à portée du pouce, la liste défile dessous. */}
      <Button kind="action" size="big" wide disabled={!chosen} onPress={() => chosen && onStart(chosen)}>{t(into ? "albumStartInto" : "albumStart")}</Button>
      <Group label={idle ? t("albumRecent") : undefined} albums={library} chosen={chosen?.key ?? null} onSelect={setChosen} />
      <Group label={t("albumImports")} albums={imported} chosen={chosen?.key ?? null} onSelect={setChosen} />
      {none ? <Txt tone="ink3" center>{t("albumNone")}</Txt> : null}
    </>
  );
}

const st = StyleSheet.create({
  row: { minHeight: 62, flexDirection: "row", alignItems: "center", gap: 13 },
  words: { flex: 1, minWidth: 0, gap: 2 },
});
