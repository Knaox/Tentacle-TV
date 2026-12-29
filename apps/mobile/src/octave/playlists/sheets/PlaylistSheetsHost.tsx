/** Octave mobile — la feuille de playlist ouverte, une à la fois : importer, nommer, supprimer, partager, ses personnes. */
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { MusicPlaylist } from "@tentacle-tv/shared/music";
import { Sheet } from "@/kit/shell";
import { useLastValue } from "../../pages/ui/useLastValue";
import { MembersBody } from "../members/MembersSheet";
import { playlistFacts } from "../playlistFacts";
import { ConfirmBody } from "./ConfirmSheet";
import { ImportFlow } from "./ImportSheet";
import { NameBody } from "./NameSheet";
import { closePlaylistSheet, usePlaylistSheet, type PlaylistSheet } from "./playlistSheetStore";
import { ShareBody } from "./ShareSheet";
import { useMobilePlaylistManage } from "./useMobilePlaylistManage";

export function PlaylistSheetsHost() {
  const sheet = usePlaylistSheet();
  const importing = sheet?.kind === "import" ? sheet : null;
  const other = sheet && sheet.kind !== "import" ? sheet : null;
  const shown = useLastValue(other);
  return (
    <>
      <ImportFlow open={importing !== null} prefill={importing?.prefill} autoStart={!!importing?.autoStart} into={importing?.into ?? null} />
      <Sheet visible={other !== null} onClose={closePlaylistSheet}>{shown ? bodyOf(shown) : null}</Sheet>
    </>
  );
}

/** Une feuille par playlist et par geste (`key`) : en changer repart d'une feuille neuve. */
function bodyOf(sheet: Exclude<PlaylistSheet, { kind: "import" }>): ReactNode {
  if (sheet.kind === "create") return <NameBody key="create" />;
  const { kind, playlist } = sheet;
  const key = `${kind}:${playlist.jellyfinId}`;
  if (kind === "rename") return <NameBody key={key} playlist={playlist} />;
  if (kind === "share") return <ShareBody key={key} playlist={playlist} />;
  return kind === "delete" ? <DeleteBody key={key} playlist={playlist} /> : <MembersBody key={key} playlist={playlist} />;
}

/** Ce qui arrive aux titres en attente est dit avant. */
function DeleteBody({ playlist }: { playlist: MusicPlaylist }) {
  const { t } = useTranslation("music");
  const { deletePlaylist } = useMobilePlaylistManage();
  const waiting = playlistFacts(playlist).total - playlist.trackCount;
  return (
    <ConfirmBody
      icon="trash-regular" title={t("playlistManage.deleteTitle", { name: playlist.name })} confirm={t("playlistManage.deleteConfirm")}
      text={waiting > 0 ? t("playlistManage.deleteMessageWaiting", { count: waiting }) : t("playlistManage.deleteMessage")}
      onCancel={closePlaylistSheet} onConfirm={() => { closePlaylistSheet(); void deletePlaylist(playlist); }}
    />
  );
}
