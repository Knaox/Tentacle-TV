import type { JellyfinClient } from "@tentacle-tv/api-client";
import { resolveBannerImage, type MediaItem } from "@tentacle-tv/shared";
import { backdropWidthFor } from "@tentacle-tv/tv-core";
import { RENDER_TIER } from "../../platform/renderTier";
import { EPISODE_CARD } from "../../redesign/screens/detail/EpisodeCard";
import { EXTRA_CARD } from "../../redesign/screens/detail/ExtrasRow";
import { skinOfArtwork } from "../../redesign/skin/artworkSkin";
import type { Skin } from "../../redesign/skin/skin";
import { blurHashOf, posterUriOf } from "../cards/cardArtwork";
import { FOCUS_ZOOM, imagePixels } from "../cards/imagePixels";

/**
 * Les images de la fiche refondue. Les tailles sont en PIXELS, à l'échelle de
 * l'interface (`imagePixels`) : le double des points sur l'Apple TV 4K (×2),
 * la taille affichée — agrandissement du focus compris — sur Android TV
 * (1080p) ; sauf pour le fond (plein cadre, sous ses voiles : 1920 suffisent).
 * Une image que la donnée dit absente n'est jamais demandée : pas de 404 à la
 * chaîne sur une fiche pauvre.
 */

/** Lite : 960 (`backdropWidthFor`, tv-core) — un fond sous ses voiles. */
const BACKDROP_WIDTH = backdropWidthFor(RENDER_TIER, 1920);
/**
 * Les vignettes d'un épisode et d'un extra, agrandies au focus et à la taille des
 * cartes réglée ; une petite carte garde l'image de la normale, déjà en cache.
 */
const stillPixels = (width: number, scale: number) => imagePixels(width * Math.max(1, scale), FOCUS_ZOOM);
/** L'affiche calée à droite, quand le titre n'a pas d'image de fond : la hauteur de la scène. */
const SCENE_POSTER_HEIGHT = 1080;

const withTag = (tag: string | undefined) => (tag ? { tag } : {});

/**
 * Le fond plein cadre : celui de l'œuvre (sinon celui dont elle hérite) ;
 * pour un épisode, SON image 16:9, sinon le fond de sa série
 * (`resolveBannerImage`). Jamais une affiche 2:3 étirée : sans fond, elle se
 * cale à droite de la scène (`detailPosterUri`).
 */
export function detailBackdropUri(client: JellyfinClient, item: MediaItem): string | undefined {
  const options = { width: BACKDROP_WIDTH, quality: 80 };
  if (item.Type === "Episode") {
    const image = resolveBannerImage(item);
    return image ? client.getImageUrl(image.id, image.type, { ...options, ...withTag(image.tag) }) : undefined;
  }
  const own = item.BackdropImageTags?.[0];
  if (own) return client.getImageUrl(item.Id, "Backdrop", { ...options, tag: own });
  const inherited = item.ParentBackdropImageTags?.[0];
  if (inherited && item.ParentBackdropItemId) {
    return client.getImageUrl(item.ParentBackdropItemId, "Backdrop", { ...options, tag: inherited });
  }
  return undefined;
}

/** L'affiche de la scène, demandée seulement quand le titre n'a pas d'image de fond. */
export function detailPosterUri(client: JellyfinClient, item: MediaItem): string | undefined {
  return posterUriOf(client, item, SCENE_POSTER_HEIGHT);
}

/**
 * La couleur du titre, tirée de l'empreinte de l'image que la fiche montre :
 * son fond, sinon son affiche, sinon sa vignette — sinon celles de sa série.
 */
export function detailSkin(item: MediaItem | undefined, series?: MediaItem): Skin {
  for (const source of [item, series]) {
    const hash = blurHashOf(source, "Backdrop") ?? blurHashOf(source, "Primary") ?? blurHashOf(source, "Thumb");
    if (hash) return skinOfArtwork(hash);
  }
  return skinOfArtwork();
}

/** L'image d'un épisode, seulement s'il en a une : sans elle, la vignette dit son numéro. */
export function episodeStillUri(client: JellyfinClient, episode: MediaItem, scale: number): string | undefined {
  const tag = episode.ImageTags?.Primary;
  return tag ? client.getImageUrl(episode.Id, "Primary", { width: stillPixels(EPISODE_CARD.width, scale), quality: 80, tag }) : undefined;
}

/** La vignette d'un extra LOCAL (fichier du serveur) ; une vidéo distante porte la sienne. */
export function localExtraUri(client: JellyfinClient, itemId: string, scale: number): string {
  return client.getImageUrl(itemId, "Primary", { width: stillPixels(EXTRA_CARD.width, scale), quality: 80 });
}
