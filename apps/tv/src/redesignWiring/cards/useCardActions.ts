import { useCallback, useMemo } from "react";
import { useNavigation, useRoute } from "@react-navigation/native";
import type { NativeStackNavigationProp } from "@react-navigation/native-stack";
import {
  recoMarkerItem,
  useCardRatingTarget,
  useCardToggles,
  useDeleteRating,
  useMediaItem,
  useRateItem,
  useResolvePlayTarget,
  useSaveRecoProviderFilter,
  useSendRecoFeedback,
} from "@tentacle-tv/api-client";
import {
  resolveCardOverlay,
  type CardOverlay,
  type CardOverlayVariant,
  type CardToggleStates,
  type MediaItem,
} from "@tentacle-tv/shared";
import { recoKeyOf, sheetRatingOf } from "@tentacle-tv/tv-core";
import type { RootStackParamList } from "../../navigation/types";
import { sheetLibraryId, sheetVariant, type CardSheetTarget } from "../../components/cards/actions/cardSheetTarget";
import { useCardSheetPlay, type CardSheetPlay } from "../../components/cards/actions/useCardSheetPlay";
import { useTVUserScore } from "../../components/cards/actions/useTVUserScore";
import type { SheetActionKind } from "../../redesign/screens/sheet/ActionSheetView";
import { useOpenDetail } from "../detail/useOpenDetail";

/**
 * Les actions d'UNE carte, pour le volet de l'appui long
 * (`useSheetModel`) — sur Apple TV, la carte n'en porte aucune. Le modèle
 * partagé du survol (`resolveCardOverlay`) décide de ce qui est offert,
 * `useCardToggles` des bascules, `useCardSheetPlay` de la lecture,
 * `useCardRatingTarget` et `useTVUserScore` de la note. Le volet en tire
 * ses lignes par `sheetActionEntries` (la lecture toujours en tête : le
 * volet remplace la carte). « Plus d'infos » suit la suite de fiches
 * (`useOpenDetail`) : ouverte sur une fiche, la fiche d'un autre titre la
 * remplace.
 */

export interface CardActionsOptions {
  /** Un geste qui QUITTE la carte (lire, la fiche, le refus, le filtre) : le
   *  panneau se ferme d'abord. */
  onLeave?: () => void;
}

export interface CardActions {
  variant: CardOverlayVariant;
  /** Le titre : sa fiche complète dès qu'elle est là, sinon ce que la carte en sait. */
  face: MediaItem;
  /** « Ne plus me proposer » peut s'offrir : les recommandations savent nommer ce titre. */
  dismissable: boolean;
  overlay: CardOverlay;
  states: CardToggleStates;
  play: CardSheetPlay | null;
  /** La note posée (sur 10) ; `pending` tant que sa cible ou la liste des
   *  notes se résolvent ; null : rien à noter. */
  rating: { current: number | null; pending: boolean } | null;
  onAction: (kind: SheetActionKind) => void;
  /** Pose la note (1 à 10, demi-étoiles comprises) ; `null` la retire. */
  onRate: (score: number | null) => void;
}

export function useCardActions(target: CardSheetTarget, { onLeave }: CardActionsOptions = {}): CardActions {
  const navigation = useNavigation<NativeStackNavigationProp<RootStackParamList>>();
  // Depuis le lecteur (la fin d'un épisode), lire REMPLACE la lecture en cours :
  // y « naviguer » ne ferait que rester sur la même page.
  const inPlayer = useRoute().name === "Player";
  const { openTitle } = useOpenDetail();
  const variant = sheetVariant(target);
  const libraryId = sheetLibraryId(target);
  const inLibrary = libraryId !== null;

  // La fiche COMPLÈTE, sur la clé de l'écran de détail : un `UserData` que les
  // bascules patchent sous les yeux, les `ProviderIds` de la note. En
  // attendant, le visage de la carte suffit — sauf pour la note : une carte de
  // grille n'a pas ses `ProviderIds`, et sa cible de note n'est pas encore SUE.
  const { data: full, isLoading: fullLoading } = useMediaItem(libraryId ?? undefined);
  const face = useMemo<MediaItem>(
    () => full ?? (target.kind === "reco" ? recoMarkerItem(target.item) : target.item),
    [full, target],
  );

  const play = useCardSheetPlay(inLibrary ? face : null);
  const toggles = useCardToggles(face);
  const rating = useCardRatingTarget(face, { scope: variant === "landscape" ? "item" : "series", enabled: true });
  // `undefined` tant que la liste des notes n'est pas là : l'échelle attend.
  const score = useTVUserScore(rating.identity);
  const { mutate: rateItem } = useRateItem();
  const { mutate: removeRating } = useDeleteRating();
  const resolvePlay = useResolvePlayTarget();
  const { mutate: sendFeedback } = useSendRecoFeedback();
  const { mutate: saveFilter } = useSaveRecoProviderFilter();

  // « Pas encore su » (la fiche complète en route) n'est pas « non notable » :
  // la note reste en attente — le panneau n'entre pas avant de savoir
  // (tv-core `sheetRatingOf`).
  const sheetRating = sheetRatingOf({
    target: rating.identity !== null,
    resolving: rating.pending,
    itemLoading: inLibrary && full === undefined && fullLoading,
    score,
  });
  const overlay = resolveCardOverlay({
    variant,
    inLibrary,
    playable: play !== null,
    resume: play?.resume,
    rateable: sheetRating !== null,
    // Rien ne se garde hors ligne sur un téléviseur.
    offline: false,
  });

  const startPlay = useCallback(async () => {
    // L'épisode d'une série encore en résolution : le geste le résout, sur la
    // même clé de cache ; rien à lire (série terminée entre-temps) → la fiche.
    const itemId = play?.itemId ?? (await resolvePlay(face));
    onLeave?.();
    if (itemId && inPlayer) navigation.replace("Player", { itemId });
    else if (itemId) navigation.navigate("Player", { itemId });
    else openTitle(face);
  }, [play?.itemId, resolvePlay, face, onLeave, navigation, inPlayer, openTitle]);

  // Une recommandation porte sa clé ; un titre de la bibliothèque, celle de l'identité de sa note.
  const recoKey = target.kind === "reco" ? target.item.key : recoKeyOf(rating.identity);
  const { toggle } = toggles;
  const onAction = useCallback(
    (kind: SheetActionKind) => {
      switch (kind) {
        case "play":
          void startPlay();
          return;
        case "watchlist":
        case "favorite":
        case "watched":
          // Les bascules restent sur place : leurs libellés et glyphes basculent sous les yeux.
          toggle(kind);
          return;
        case "details":
          onLeave?.();
          openTitle(face);
          return;
        case "dismiss":
          if (recoKey) sendFeedback({ itemKey: recoKey, action: "dismissed" });
          // Une recommandation s'en va de sa rangée : le volet aussi. Un titre de la
          // bibliothèque reste où il est, le volet le dit et reste ouvert.
          if (target.kind === "reco") onLeave?.();
          return;
        case "providersAll":
          onLeave?.();
          saveFilter([]);
          return;
        default:
          // « Garder hors ligne », « Demander » : rien de tel sur un téléviseur.
          return;
      }
    },
    [target, recoKey, startPlay, toggle, onLeave, openTitle, face, sendFeedback, saveFilter],
  );

  const { identity, jellyfinItemId } = rating;
  const onRate = useCallback(
    (next: number | null) => {
      if (!identity) return;
      if (next === null) {
        removeRating(identity);
        return;
      }
      // Hors bibliothèque, la note vit sur le tmdb : un visage `reco:…` n'est
      // pas un item Jellyfin à qui la rattacher.
      rateItem({ ...identity, jellyfinItemId: inLibrary ? jellyfinItemId ?? undefined : undefined, score: next });
    },
    [identity, jellyfinItemId, inLibrary, rateItem, removeRating],
  );

  return {
    variant,
    face,
    dismissable: recoKey !== null,
    overlay,
    states: toggles.states,
    play,
    rating: sheetRating,
    onAction,
    onRate,
  };
}
