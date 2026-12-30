import type { MediaItem } from "@tentacle-tv/shared";
import type { CreditsModel } from "../../redesign/screens/detail/detailTypes";
import type { Translate } from "./detailModels";

/**
 * Le générique de la fiche, tiré des `People` et des `Studios` que l'item porte
 * déjà (`useMediaItem` les demande) : aucune requête de plus. Qui signe le
 * titre, qui y joue, qui en écrit la musique — des noms, rien d'autre. Pur.
 */

/** Au-delà, des seconds rôles que l'écran n'a pas la place de dire. */
const CAST_MAX = 20;

export function creditsOf(item: MediaItem, t: Translate): CreditsModel | null {
  const namesOf = (...types: string[]) => [...new Set((item.People ?? []).filter((person) => types.includes(person.Type)).map((person) => person.Name).filter(Boolean))];
  const series = item.Type === "Series";
  const directors = namesOf("Director");
  const signed = directors.length > 0 || !series ? directors : namesOf("Creator", "Writer");
  const studio = series ? (item.Studios ?? []).map((entry) => entry.Name).slice(0, 1) : [];
  const cast = namesOf("Actor").slice(0, CAST_MAX);
  const music = namesOf("Composer");
  const credits: CreditsModel = {
    by: [
      { label: t(series ? "mueDetail:billSeries" : "mueDetail:billFilm"), names: signed },
      { label: t("tvDetail:billBy"), names: studio },
    ].filter((group) => group.names.length > 0),
    cast: cast.length > 0 ? { label: t("mueDetail:billCast"), names: cast } : undefined,
    music: music.length > 0 ? { label: t("mueDetail:billMusic"), names: music } : undefined,
  };
  return credits.by.length > 0 || credits.cast || credits.music ? credits : null;
}
