/** Un genre, un studio, parcourus sans quitter la recherche : son nom, combien de titres, et tous ses titres. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { originOf, holdTile, useAimTile, useOpenTile, useRating, useSpoken } from "@/components/catalog/tile";
import { PageTrouble, WallWaiting } from "@/components/catalog/WallStates";
import { EmptyLine, GiantTitle, Grid, PosterCard, RoundButton, Txt, useGrid } from "@/kit";
import { useCounts } from "@/hooks/useCounts";

export interface Browsed {
  kind: "genre" | "studio";
  name: string;
}

const IMAGES = { posterHeight: 450, bannerHeight: 0, logoHeight: 0, quality: 82 };

export const SearchBrowse = memo(function SearchBrowse({ browsed, onBack }: { browsed: Browsed; onBack: () => void }) {
  const { t } = useTranslation(["search", "common", "library"]);
  const { counted } = useCounts();
  const grid = useGrid();
  const open = useOpenTile();
  const aim = useAimTile();
  const rating = useRating();
  const spoken = useSpoken();
  const { data, status, reload } = useCoreQuery({ domain: "library", type: "searchBrowseScreen", target: browsed, imageSizes: IMAGES });
  return (
    <>
      <View style={st.head}>
        <RoundButton size={44} icon="caret_left-bold" label={t("common:back")} onPress={onBack} />
        <Txt kind="note" tone="ink3">{t(browsed.kind === "genre" ? "search:genre" : "search:studio")}</Txt>
      </View>
      <GiantTitle size="page">{browsed.name}</GiantTitle>
      <Txt tone="ink2" num style={st.count}>{data ? `${t("search:inLibrary", counted(data.total))}. ${t("search:sortedByYear")}.` : " "}</Txt>
      {status === "loading" ? <WallWaiting grid={grid} /> : null}
      {status === "refused" ? <PageTrouble onRetry={() => void reload()} /> : null}
      {data && data.tiles.length === 0 ? <EmptyLine title={t("library:emptyFilteredTitle")} /> : null}
      {data ? (
        // Cent vingt titres au plus : ils se posent d'un coup.
        <Grid
          items={data.tiles} keyOf={(tile) => tile.key}
          render={(tile, cell) => (
            <PosterCard
              bare width={cell} title={tile.title} picture={tile.poster} origin={originOf(tile)} rating={rating(tile.rating)} seen={tile.watched} progress={tile.progress}
              spoken={spoken(tile)} onPressIn={() => aim(tile)} onPress={() => open(tile)} onLongPress={() => holdTile(tile)}
            />
          )}
        />
      ) : null}
    </>
  );
});

const st = StyleSheet.create({
  head: { flexDirection: "row", alignItems: "center", gap: 12, marginBottom: 14 },
  count: { marginTop: 10, marginBottom: 20 },
});
