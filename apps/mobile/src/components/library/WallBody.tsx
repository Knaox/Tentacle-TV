/** Le mur d'une bibliothèque, ou ce qui tient sa place : l'attente à sa forme, une panne, rien. */
import { StyleSheet } from "react-native";
import type { SharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import { PosterWall } from "@/components/catalog/PosterWall";
import { PageTrouble, WallWaiting } from "@/components/catalog/WallStates";
import { Button, Gutter, Message, useGutters, type GridLayout } from "@/kit";
import type { Wall } from "./useWall";

interface WallBodyProps {
  wall: Wall;
  grid: GridLayout;
  scrollY: SharedValue<number>;
  top: SharedValue<number>;
  marked: string | null;
  tints?: readonly (string | undefined)[];
  narrowed: boolean;
  onOpen: (tile: TitleTile) => void;
  onHold?: (tile: TitleTile) => void;
  onReset: () => void;
}

export function WallBody({ wall, grid, scrollY, top, marked, tints, narrowed, onOpen, onHold, onReset }: WallBodyProps) {
  const { t } = useTranslation(["library", "common"]);
  const { left, right } = useGutters();
  if (wall.status === "loading") return <Gutter><WallWaiting grid={grid} /></Gutter>;
  if (wall.status === "refused") return <Gutter style={st.state}><PageTrouble onRetry={() => void wall.reload()} /></Gutter>;
  if (wall.tiles.length === 0) {
    return (
      <Gutter style={st.state}>
        <Message art={{ icon: "film_strip-regular" }} title={t(narrowed ? "library:emptyFilteredTitle" : "library:emptyTitle")} text={t(narrowed ? "library:emptyFilteredHint" : "library:emptyHint")}>
          {narrowed ? <Button onPress={onReset}>{t("common:resetFilters")}</Button> : null}
        </Message>
      </Gutter>
    );
  }
  return (
    <PosterWall
      tiles={wall.tiles} grid={grid} scrollY={scrollY} top={top} marked={marked} tints={tints} onOpen={onOpen} onHold={onHold} onEnd={wall.more}
      style={{ marginLeft: left, marginRight: right }}
    />
  );
}

const st = StyleSheet.create({ state: { paddingTop: 28 } });
