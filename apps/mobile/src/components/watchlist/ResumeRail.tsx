/** « Là où vous en étiez », dans Ma liste : un appui REPREND, un appui long ouvre la feuille. */
import { memo, useCallback } from "react";
import { useTranslation } from "react-i18next";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import type { WallResume } from "@tentacle-tv/core/generated/WallResume";
import { Rail, ResumeCard, Section, useKitSize } from "@/kit";
import { aimPlayer, openPlayer } from "@/player/openPlayer";
import { originOf } from "@/components/catalog/tile";
import { useWords } from "@/components/collection/useWords";

export const ResumeRail = memo(function ResumeRail({ titles, onHold }: { titles: readonly WallResume[]; onHold?: (tile: TitleTile) => void }) {
  const { t } = useTranslation(["watchlist", "cards"]);
  const { pad } = useKitSize();
  const words = useWords();
  const render = useCallback(({ tile, left, frame }: WallResume) => (
    <ResumeCard
      title={tile.title} note={words(left) || tile.episode} picture={tile.wide ?? tile.poster} still={frame} origin={originOf(tile)} progress={tile.progress ?? 0}
      spoken={t("resumeNamed", { title: tile.title })} holdLabel={t("cards:moreActions")}
      onPressIn={() => aimPlayer(tile.id)} onPress={() => openPlayer(tile.id)} onLongPress={onHold ? () => onHold(tile) : undefined}
    />
  ), [words, t, onHold]);
  if (titles.length === 0) return null;
  return (
    <Section title={t("resumeTitle")} style={{ marginTop: 24, marginBottom: 14 }}>
      <Rail items={titles} keyOf={(one) => one.tile.key} itemWidth={pad ? 188 : 152} render={render} />
    </Section>
  );
});
