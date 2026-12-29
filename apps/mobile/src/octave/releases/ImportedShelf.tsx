/**
 * Octave mobile — « Vos imports » : les sorties importées par le compte, en tête de l'onglet Albums de la
 * Bibliothèque, rendues comme tout album (même carte, pastille « Importé »). Sans import, ou sans extension qui en tienne : rien.
 * Le bord de la page est celui de l'en-tête qui la porte (l'étagère a sa propre marge).
 */

import { memo } from "react";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { MusicAlbum } from "@tentacle-tv/shared/music";
import { AlbumCard } from "../pages/ui/Cards";
import { rowsOf } from "../pages/ui/rowArt";
import { Shelf } from "../pages/ui/Shelf";

export const ImportedShelf = memo(function ImportedShelf() {
  const { t } = useTranslation("musicReleases");
  const albums = rowsOf<MusicAlbum>(useCoreQuery({ domain: "octave", type: "releaseShelf" }).data ?? []);
  return <Shelf title={t("importedRow")} items={albums} keyOf={(album) => album.key} render={(album, width) => <AlbumCard album={album} width={width} />} />;
});
