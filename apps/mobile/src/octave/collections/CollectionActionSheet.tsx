/**
 * Octave mobile — la FEUILLE d'un album, d'un artiste ou d'une playlist (appui maintenu, « ⋯ ») : le modèle partagé du bureau
 * (`useCollectionMenu`), en groupes séparés d'un trait, et ce que la page y ajoute (« Enrichir », « Trier », « Importer »). Le
 * cœur et l'ordre se font ici ; le reste passe à la feuille qui le sait. Hors ligne, seul l'ORDRE se règle : les autres lignes sont
 * éteintes, et la feuille dit pourquoi.
 */
import { Fragment } from "react";
import { useTranslation } from "react-i18next";
import { useCollectionMenu, useToggleShelfFavorite } from "@tentacle-tv/api-client";
import { collectionActionLabelKey, groupCollectionActions, type CollectionActionId } from "@tentacle-tv/shared/octave";
import { Divider, OptionRow, Txt, type IconName } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { haptic } from "@/utils/haptics";
import { showNotice } from "../pages/env/notices";
import { SheetHead } from "../pages/ui/SheetHead";
import { useCoverFace } from "../pages/ui/useCoverFace";
import { useLastValue } from "../pages/ui/useLastValue";
import { openPlaylistSheet } from "../playlists/sheets/playlistSheetStore";
import { useMobilePlaylistManage } from "../playlists/sheets/useMobilePlaylistManage";
import { subjectName, subjectNote, subjectPicture, SubjectArt } from "./collectionSubject";
import { closeCollectionSheet, useCollectionSheet, type CollectionSheetRequest } from "./collectionSheetStore";

const ICONS: Record<CollectionActionId, IconName> = {
  favorite: "heart-regular", unfavorite: "heart-fill", moveTop: "arrow_line_up-regular", reorder: "arrows_down_up-regular",
  newTracksTop: "sort_ascending-regular", newTracksBottom: "sort_descending-regular", edit: "pencil_simple-regular", duplicate: "copy-regular",
  shareWith: "users_three-regular", shareLink: "link-regular", members: "users_three-regular", leave: "sign_out-regular", delete: "trash-regular",
};

function Actions({ request }: { request: CollectionSheetRequest }) {
  const { t } = useTranslation("musicFavorites");
  const { t: tm } = useTranslation("music");
  const { t: to } = useTranslation("musicOffline");
  const offline = useOfflineMode();
  const { subject, shelf, onReorder, extra = [] } = request;
  const menu = useCollectionMenu(subject, shelf);
  const favorite = useToggleShelfFavorite();
  const manage = useMobilePlaylistManage();
  const playlist = subject.section === "playlists" && subject.item.kind === "library" ? subject.item.playlist : null;
  const name = subjectName(subject);

  const love = (on: boolean) => {
    haptic("success");
    favorite.mutate({ subject, favorite: on }, {
      onSuccess: () => showNotice("success", t(on ? "added" : "removed", { name })),
      onError: () => showNotice("error", t("failed")),
    });
  };
  const run = (id: CollectionActionId) => {
    closeCollectionSheet();
    if (id === "favorite" || id === "unfavorite") return love(id === "favorite");
    if (id === "reorder") return onReorder?.();
    if (id === "moveTop" || id === "newTracksTop" || id === "newTracksBottom") {
      haptic("commit");
      return menu.run(id);
    }
    if (!playlist) return undefined;
    switch (id) {
      case "edit": return openPlaylistSheet({ kind: "rename", playlist });
      case "duplicate": return void manage.duplicate(playlist);
      case "shareLink": return openPlaylistSheet({ kind: "share", playlist });
      case "delete": return openPlaylistSheet({ kind: "delete", playlist });
      // Les personnes d'une playlist : la partager, les voir, la quitter (confirmé dans la feuille).
      default: return openPlaylistSheet({ kind: "members", playlist });
    }
  };

  // « Réordonner » n'a de sens que là où la page sait passer en mode glisser.
  const groups = groupCollectionActions(menu.actions.filter((action) => action.id !== "reorder" || onReorder));
  return (
    <SheetScroll>
      <SheetHead art={<SubjectArt subject={subject} size={60} />} title={name} note={subjectNote(subject, tm)} />
      {offline ? <Txt kind="note" tone="ink2">{to("view.offlineHint")}</Txt> : null}
      {extra.map(({ key, icon, title, on, disabled, onPress }) => (
        <OptionRow key={key} icon={icon} title={title} on={on} disabled={disabled} onPress={() => { closeCollectionSheet(); onPress(); }} />
      ))}
      {groups.map((group, rank) => (
        <Fragment key={group[0]!.id}>
          {rank > 0 || extra.length > 0 ? <Divider /> : null}
          {group.map((action) => (
            <OptionRow
              key={action.id} icon={ICONS[action.id]} title={t(collectionActionLabelKey(action.id))}
              // Un choix (où entrent les nouveaux titres) : celui en vigueur porte la coche.
              on={action.checked} danger={action.destructive}
              disabled={offline && action.id !== "moveTop" && action.id !== "reorder"} onPress={() => run(action.id)}
            />
          ))}
        </Fragment>
      ))}
    </SheetScroll>
  );
}

export function CollectionActionSheet() {
  const request = useCollectionSheet();
  const shown = useLastValue(request);
  const picture = shown ? subjectPicture(shown.subject) : null;
  const face = useCoverFace(picture?.id ?? null, picture?.url);
  return <Sheet visible={request !== null} onClose={closeCollectionSheet} face={face} label={shown ? subjectName(shown.subject) : undefined}>{shown ? <Actions request={shown} /> : null}</Sheet>;
}
