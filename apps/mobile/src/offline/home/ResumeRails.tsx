import { memo, useCallback } from "react";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import type { OfflineHomeCard } from "@tentacle-tv/core/generated/OfflineHomeCard";
import { Rail, ResumeCard, Section, useKitSize } from "@/kit";
import { aimPlayer, openPlayer } from "@/player/openPlayer";
import { stillOf } from "../parts/localArt";
import { nameText, timeText, type Say } from "../parts/words";

interface Props {
  resume: readonly OfflineHomeCard[];
  nextUp: readonly OfflineHomeCard[];
  /** Le titre de la scène : il ne se redit pas juste dessous. */
  heroId: string | null;
}

/** « Reprendre » et « À suivre » : un appui lit, un appui long ouvre la fiche. */
export const ResumeRails = memo(function ResumeRails({ resume, nextUp, heroId }: Props) {
  const { t } = useTranslation("offline");
  return (
    <>
      <Cards title={t("homeResumeSection")} cards={resume.filter((card) => card.itemId !== heroId)} />
      <Cards title={t("homeNextUp")} cards={nextUp.filter((card) => card.itemId !== heroId)} />
    </>
  );
});

function Cards({ title, cards }: { title: string; cards: readonly OfflineHomeCard[] }) {
  const { t } = useTranslation(["offline", "downloads"]);
  const say = t as Say;
  const { pad } = useKitSize();
  const router = useRouter();
  const render = useCallback((card: OfflineHomeCard) => {
    const episode = card.name.key !== null;
    const left = card.minutesLeft === null ? null : t("offline:minutesToGo", { time: timeText(card.minutesLeft, say) });
    const line = episode ? nameText({ ...card.name, key: "downloads:episodeLine" }, say) : null;
    return (
      <ResumeCard
        title={episode ? card.name.series : card.name.title} note={left ?? line ?? undefined} spoken={nameText(card.name, say)}
        picture={stillOf(card.itemId, episode)} progress={(card.percent ?? 0) / 100}
        onPressIn={() => aimPlayer(card.playItemId)} onPress={() => openPlayer(card.playItemId)}
        onLongPress={() => router.push(`/media/${card.detailId}`)} holdLabel={t("offline:openTitle")}
      />
    );
  }, [t, say, router]);
  if (cards.length === 0) return null;
  return <Section title={title}><Rail items={cards} keyOf={(card) => card.key} render={render} itemWidth={pad ? 188 : 152} /></Section>;
}
