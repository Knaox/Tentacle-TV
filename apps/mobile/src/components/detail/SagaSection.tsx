import { memo } from "react";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { PosterCard, Rail, Section } from "@/kit";
import { useWords } from "@/components/collection/useWords";
import { openTitleSheet } from "@/title/titleSheetStore";
import { useAimTitle } from "@/title/useAimTitle";

/** Les tailles d'image d'une rangée d'affiches. */
const IMAGES = { posterHeight: 450, bannerHeight: 400, logoHeight: 160, quality: 90 };

/** LA SAGA d'un film : ses volets dans l'ordre de leur sortie, ceux qui manquent compris quand une extension sait les demander. */
export const SagaSection = memo(function SagaSection({ collectionId, currentId }: { collectionId: number; currentId: string }) {
  const { t, i18n } = useTranslation(["titleMobile", "media"]);
  const router = useRouter();
  const aim = useAimTitle();
  const words = useWords();
  const { data: saga } = useCoreQuery({ domain: "library", type: "ficheSaga", collectionId, currentId, lang: i18n.language.slice(0, 2), imageSizes: IMAGES });
  if (!saga || saga.parts.length < 2) return null;
  return (
    <Section title={saga.name ?? t("media:sagaFallbackTitle")} note={saga.count.map(words).join(", ")}>
      <Rail
        items={saga.parts} keyOf={(part) => part.key}
        render={(part) => {
          const { id, titleKey, title, poster } = part;
          const ask = () => { if (id) openTitleSheet({ id, title, poster, onFiche: part.current }); else if (titleKey) openTitleSheet({ key: titleKey, year: part.year, title, poster }); };
          return (
            <PosterCard
              title={title} note={part.note.map(words).join(", ")}
              picture={poster} seen={part.seen} marked={part.current} origin={id ? `media:${id}` : undefined}
              onPressIn={id ? () => aim(id) : undefined} onLongPress={ask} holdLabel={t("moreGestures")}
              onPress={part.current ? undefined : id ? () => router.push(`/media/${id}`) : ask}
            />
          );
        }}
      />
    </Section>
  );
});
