import { memo, useMemo } from "react";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { PosterCard, Rail, Section } from "@/kit";
import type { SagaCue } from "@tentacle-tv/core/generated/SagaCue";
import type { SagaViewModel } from "@tentacle-tv/core/generated/SagaViewModel";
import { openTitleSheet } from "@/title/titleSheetStore";
import { useAimTitle } from "@/title/useAimTitle";

/** Les tailles d'image d'une rangée d'affiches. */
const IMAGES = { posterHeight: 450, bannerHeight: 400, logoHeight: 160, quality: 90 };

interface Part {
  key: string;
  title: string;
  year: string | null;
  position: number | null;
  cue: SagaCue | null;
  poster: string | null;
  seen: boolean;
  /** Dans la bibliothèque : son identifiant. Sinon : sa clé TMDB, il se demande. */
  id: string | null;
  tmdb: string | null;
}

/** Les volets de la bibliothèque et ceux qui manquent, chacun à sa place dans la saga. */
function partsOf(saga: SagaViewModel, posters: readonly (string | null)[]): Part[] {
  const parts: Part[] = saga.entries.map(({ item, position, cue }, i) => ({
    key: item.Id, title: item.Name, year: item.ProductionYear ? String(item.ProductionYear) : null, position, cue,
    poster: posters[i] ?? null, seen: item.UserData?.Played === true, id: item.Id, tmdb: null,
  }));
  for (const { key, item, position, cue, at } of [...saga.absent].sort((a, b) => a.at - b.at)) {
    parts.splice(Math.min(at, parts.length), 0, {
      key, title: item.title, year: item.year ? String(item.year) : null, position, cue, poster: item.imageUrl, seen: false, id: null,
      tmdb: item.tmdbId ? `movie:${item.tmdbId}` : null,
    });
  }
  return parts;
}

/** LA SAGA d'un film : ses volets dans l'ordre de leur sortie, ceux qui manquent compris quand une extension sait les demander. */
export const SagaSection = memo(function SagaSection({ collectionId, currentId }: { collectionId: number; currentId: string }) {
  const { t, i18n } = useTranslation(["titleMobile", "media"]);
  const router = useRouter();
  const aim = useAimTitle();
  const { data: saga } = useCoreQuery({ domain: "library", type: "ficheSaga", collectionId, currentId, lang: i18n.language.slice(0, 2) });
  const { data: cards } = useCoreQuery(saga ? { domain: "library", type: "cardModels", items: saga.entries.map((entry) => entry.item), imageSizes: IMAGES } : null);
  const parts = useMemo(() => (saga ? partsOf(saga, (cards ?? []).map((card) => card.posterUrl)) : []), [saga, cards]);
  if (!saga || parts.length < 2) return null;
  const cueText = (cue: SagaCue | null) => (cue === "current" ? t("sagaCurrent") : cue === "resume" ? t("media:sagaResume") : cue === "upNext" ? t("media:sagaUpNext") : null);
  const count = [t("media:sagaFilms", { count: saga.partCount ?? parts.length }), saga.watched > 0 ? t("media:sagaWatched", { count: saga.watched }) : null].filter(Boolean).join(", ");
  return (
    <Section title={saga.name ?? t("media:sagaFallbackTitle")} note={count}>
      <Rail
        items={parts} keyOf={(part) => part.key}
        render={(part) => {
          const { id, tmdb } = part;
          const face = { title: part.title, poster: part.poster };
          const ask = () => { if (id) openTitleSheet({ id, ...face, onFiche: id === currentId }); else if (tmdb) openTitleSheet({ key: tmdb, year: Number(part.year) || null, ...face }); };
          return (
            <PosterCard
              title={part.title} note={cueText(part.cue) ?? [part.position ? t("sagaPart", { position: part.position }) : null, part.year].filter(Boolean).join(", ")}
              picture={part.poster} seen={part.seen} marked={part.cue === "current"} origin={id ? `media:${id}` : undefined}
              onPressIn={id ? () => aim(id) : undefined} onLongPress={ask} holdLabel={t("moreGestures")}
              onPress={id === currentId ? undefined : id ? () => router.push(`/media/${id}`) : ask}
            />
          );
        }}
      />
    </Section>
  );
});
