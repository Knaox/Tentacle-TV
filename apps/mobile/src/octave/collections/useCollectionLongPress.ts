/**
 * Octave mobile — l'APPUI MAINTENU d'une carte (album, artiste, playlist) : il ouvre la feuille d'actions de l'élément, avec un
 * retour haptique. Rien à ouvrir (le moteur le dit sur la carte, `menu`), rien d'offert : le geste garde alors son sens d'avant.
 */

import { useCallback } from "react";
import type { MusicShelfSubject } from "@tentacle-tv/api-client";
import { haptic } from "@/utils/haptics";
import { openCollectionSheet, type CollectionSheetShelf } from "./collectionSheetStore";
import { subjectHasMenu } from "./collectionSubject";

export function useCollectionLongPress(subject: MusicShelfSubject | null, shelf?: CollectionSheetShelf, onReorder?: () => void): (() => void) | undefined {
  const open = useCallback(() => {
    if (!subject) return;
    haptic("longPress");
    openCollectionSheet({ subject, shelf, onReorder });
  }, [subject, shelf, onReorder]);
  return subject && subjectHasMenu(subject) ? open : undefined;
}
