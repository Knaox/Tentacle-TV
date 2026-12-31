/**
 * Octave mobile — LA PAGE d'un album, d'un artiste, d'un mix, d'une playlist ou d'une ambiance d'ailleurs, composée par le moteur
 * (`octave.entityView`, `core/…/octave/entity`) : ses titres rangés disque par disque, sa durée, sa date, ses notes, ce que la
 * bibliothèque en a, les parutions par type. L'écran dessine.
 */
import { useCallback, useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { askCore, useCoreQuery, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { OctaveEntityKind } from "@tentacle-tv/core/generated/octave/OctaveEntityKind";
import type { OctaveEntityView } from "@tentacle-tv/core/generated/octave/OctaveEntityView";
import type { ExternalMusicMoodMix, ExternalMusicPlaylist, MusicAlbum, MusicArtist, MusicHomeMix, MusicTrack } from "@tentacle-tv/shared/music";

interface Items {
  album: MusicAlbum;
  artist: MusicArtist;
  playlist: ExternalMusicPlaylist;
  mood: ExternalMusicMoodMix;
  homeMix: MusicHomeMix;
}

/** La vue du moteur, ses rangées dans la forme du contrat de musique. */
export interface EntityPage<K extends OctaveEntityKind> extends Omit<OctaveEntityView, "item" | "tracks" | "releases"> {
  item: Items[K];
  tracks: MusicTrack[];
  releases: { group: "albums" | "singles" | "compilations" | "live" | "other"; albums: MusicAlbum[] }[];
}

/** La même question partout : la page, sa préparation au toucher, « Lecture » d'une carte. */
export const entityIntent = (kind: OctaveEntityKind, id: string, lang: string) => ({ domain: "octave", type: "entityView", kind, id, lang }) as const;

export interface EntityQuery<K extends OctaveEntityKind> {
  /** `null` : introuvable. */
  view: EntityPage<K> | null | undefined;
  pending: boolean;
  failed: boolean;
  /** Le refus du moteur. */
  code: string | null;
  reload: () => void;
}

export function useEntityPage<K extends OctaveEntityKind>(kind: K, id: string): EntityQuery<K> {
  const { i18n } = useTranslation("music");
  const page = useCoreQuery(entityIntent(kind, id, i18n.language));
  // Un geste stable : la page le confie à ce qui la relit de temps en temps.
  const latest = useRef(page.reload);
  latest.current = page.reload;
  const reload = useCallback(() => void latest.current(), []);
  return { view: page.data as EntityPage<K> | null | undefined, pending: page.status === "loading", failed: page.status === "refused", code: page.code, reload };
}

/** Cette page est à l'écran : elle rejoint les pages consultées de l'appareil (une fois par ouverture). `null` : pas encore, ou pas elle. */
export function useVisited(kind: "album" | "artist", item: MusicAlbum | MusicArtist | null | undefined): void {
  const latest = useRef(item);
  latest.current = item;
  const key = item?.key;
  useEffect(() => {
    if (!key) return;
    void whenCoreDoorSettled().then((door) => door && latest.current && askCore(door, { domain: "octave", type: "entityVisited", kind, item: { ...latest.current } }));
  }, [kind, key]);
}
