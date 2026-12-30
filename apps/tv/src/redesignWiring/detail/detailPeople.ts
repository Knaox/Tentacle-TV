import type { JellyfinClient } from "@tentacle-tv/api-client";
import type { MediaItem } from "@tentacle-tv/shared";
import { paletteFromBlurHash } from "../../redesign/color/artworkPalette";
import type { CrewGroupModel, PersonModel } from "../../redesign/screens/detail/detailTypes";
import { blurHashOf } from "../cards/cardArtwork";
import { portraitUri } from "./detailImages";
import type { Translate } from "./detailModels";

/**
 * Casting et équipe de la fiche : les `People` et `Studios` que l'item porte
 * déjà (`useMediaItem` les demande) — aucune requête de plus. Une carte par
 * personne : Jellyfin la répète pour chacun de ses rôles.
 */

/** Au-delà, la rangée s'allongerait pour des seconds rôles que personne ne va chercher. */
const CAST_LIMIT = 16;

const CREW: ReadonlyArray<readonly [type: string, key: string]> = [
  ["Writer", "media:creditWriter"],
  ["Producer", "media:creditProducer"],
  ["Composer", "media:creditComposer"],
];

export function castOf(client: JellyfinClient, item: MediaItem): PersonModel[] {
  const seen = new Set<string>();
  const cast: PersonModel[] = [];
  for (const person of item.People ?? []) {
    if (person.Type !== "Actor" || seen.has(person.Id)) continue;
    seen.add(person.Id);
    cast.push({
      id: person.Id,
      name: person.Name,
      role: person.Role || undefined,
      imageUri: portraitUri(client, person),
      // Sans portrait, le disque garde la lumière de la personne.
      palette: paletteFromBlurHash(blurHashOf(person as MediaItem, "Primary")) ?? undefined,
    });
    if (cast.length >= CAST_LIMIT) break;
  }
  return cast;
}

/** Le générique : « un film de… » en tête (« une série de… »), puis scénario, production, musique, studio. */
export function crewOf(item: MediaItem, t: Translate): CrewGroupModel[] {
  const namesOf = (type: string) => [...new Set((item.People ?? []).filter((p) => p.Type === type).map((p) => p.Name))];
  const groups: CrewGroupModel[] = [];
  const directors = namesOf("Director");
  if (directors.length) {
    groups.push({ key: "Director", label: t(item.Type === "Series" ? "media:creditSeriesBy" : "media:creditFilmBy"), names: directors, lead: true });
  }
  for (const [type, key] of CREW) {
    const names = namesOf(type);
    if (names.length) groups.push({ key: type, label: t(key), names });
  }
  const studios = (item.Studios ?? []).map((s) => s.Name);
  if (studios.length) groups.push({ key: "Studio", label: t("media:creditStudio"), names: studios });
  return groups;
}
