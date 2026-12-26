/** Ce qu'une affiche dit d'une tuile du moteur (`TitleTile`) : ses mots, la taille de son image, sa feuille. */
import { useCallback, useMemo } from "react";
import { PixelRatio } from "react-native";
import { useRouter, type Href } from "expo-router";
import { useTranslation } from "react-i18next";
import type { CardImageSizes } from "@tentacle-tv/core/generated/CardImageSizes";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import { openTitleSheet } from "@/title/titleSheetStore";
import { useAimTitle } from "@/title/useAimTitle";

/** Les hauteurs demandées : quelques-unes seulement, pour qu'une même affiche serve partout et reste en cache. */
const STEPS = [240, 330, 450, 600] as const;

/** Les images d'une grille dont la case fait `cell` points ; `wide` : la hauteur d'une image couchée, si l'on en montre. */
export function useTileImages(cell: number, wide = 0): CardImageSizes {
  return useMemo(() => {
    const pixels = (points: number) => Math.round(points * Math.min(3, PixelRatio.get()));
    const wanted = pixels(cell * 1.5);
    return {
      posterHeight: STEPS.find((step) => step >= wanted * 0.86) ?? STEPS[STEPS.length - 1],
      bannerHeight: wide > 0 ? pixels(wide) : 0, logoHeight: 0, quality: 82,
    };
  }, [cell, wide]);
}

/** « 7,6 » : une décimale, écrite comme la langue l'écrit. */
export function useRating(): (rating: number | undefined) => string | undefined {
  const { i18n } = useTranslation();
  const comma = i18n.language.startsWith("fr");
  return useCallback((rating) => {
    if (rating === undefined) return undefined;
    const text = rating.toFixed(1);
    return comma ? text.replace(".", ",") : text;
  }, [comma]);
}

/** Ce que VoiceOver ajoute au nom d'une affiche. */
export function useSpoken(): (tile: TitleTile) => string | undefined {
  const { t } = useTranslation("cards");
  const rating = useRating();
  return useCallback((tile) => [
    tile.year ? String(tile.year) : null,
    tile.rating !== undefined ? t("communityRating", { score: rating(tile.rating) }) : null,
    tile.watched ? t("status.watched") : null,
  ].filter(Boolean).join(", ") || undefined, [t, rating]);
}

export const originOf = (tile: TitleTile): string => `media:${tile.id}`;

/** La fiche d'une tuile ; un titre à la demande n'en a pas ici : sa feuille. */
export function useOpenTile(): (tile: TitleTile) => void {
  const router = useRouter();
  return useCallback((tile) => {
    if (tile.onDemand) holdTile(tile);
    else router.push(`/media/${tile.id}${tile.query ?? ""}` as Href);
  }, [router]);
}

/** La fiche se demande dès que le doigt se pose. */
export function useAimTile(): (tile: TitleTile) => void {
  const aim = useAimTitle();
  return useCallback((tile) => { if (!tile.onDemand) aim(tile.id); }, [aim]);
}

/** L'appui long d'une affiche : la feuille de ses gestes ; d'un titre pas encore là, celle de sa demande. */
export function holdTile(tile: TitleTile): void {
  const face = { title: tile.title, poster: tile.poster };
  openTitleSheet(tile.onDemand ? { key: tile.id, year: tile.year, ...face } : { id: tile.id, ...face });
}
