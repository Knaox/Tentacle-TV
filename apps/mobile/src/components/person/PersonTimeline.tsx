/**
 * SA FILMOGRAPHIE dans l'ordre de sa vie : une ligne qui descend, un point par titre à la couleur de son affiche, l'année en
 * géant. En colonnes sur une tablette. Seuls les titres qui approchent de l'écran sont montés.
 */
import { memo, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { type SharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { LibraryPersonTitle } from "@tentacle-tv/core/generated/LibraryPersonTitle";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import { Placed, useEpoch } from "@/components/catalog/Placed";
import { originOf, holdTile, useAimTile, useOpenTile } from "@/components/catalog/tile";
import { useRowWindow } from "@/components/catalog/useRowWindow";
import { useTints } from "@/components/watchlist/useTints";
import { GiantTitle, Picture, Press, Tag, Txt, useContentWidth, useGutters, useKitSize, useSkin } from "@/kit";

/** Le titre d'une personne, tel que le mur le connaît : sa fiche et sa feuille s'ouvrent pareil. */
const tileOf = ({ card }: LibraryPersonTitle): TitleTile => ({
  key: card.id, id: card.id, kind: card.kind, title: card.name, target: card.id, watched: card.watched, favorite: false, listed: false,
  ...(card.year !== null ? { year: card.year } : {}), ...(card.imageUrl ? { poster: card.imageUrl } : {}),
});

const PHONE = { columns: 1, row: 186, poster: 104 };
const PAD = { columns: 3, row: 268, poster: 104 };
/** Une tablette debout n'a pas la place de trois. */
const UPRIGHT = { ...PAD, columns: 2 };
const ROOMY = 760;
const GAP = 22;

/** La teinte la plus franche d'une affiche : un blanc cassé ne ferait pas un point sur une page claire. */
function brightest(tints: readonly string[] | undefined): string | undefined {
  const spread = (hex: string) => {
    const parts = [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16));
    return Math.max(...parts) - Math.min(...parts);
  };
  return tints?.reduce((best, one) => (spread(one) > spread(best) ? one : best));
}

export const PersonTimeline = memo(function PersonTimeline({ titles, scrollY }: { titles: readonly LibraryPersonTitle[]; scrollY: SharedValue<number> }) {
  const { pad, width: screen } = useKitSize();
  const { left } = useGutters();
  const width = useContentWidth();
  const { columns, row, poster } = pad ? (width < ROOMY ? UPRIGHT : PAD) : PHONE;
  const cell = (width - GAP * (columns - 1)) / columns;
  const rows = useRowWindow({ scrollY, row, count: Math.ceil(titles.length / columns) });
  const epoch = useEpoch(`${screen}`);
  const from = rows.from * columns;
  const near = useMemo(() => titles.slice(from, rows.to * columns).map((title) => ({ title, tile: tileOf(title) })), [titles, from, rows.to, columns]);
  const tiles = useMemo(() => near.map((one) => one.tile), [near]);
  const tints = useTints(tiles);
  return (
    <View onLayout={rows.onLayout} style={{ height: Math.ceil(titles.length / columns) * row, marginLeft: left, width }}>
      {near.map(({ title, tile }, i) => {
        const at = from + i;
        return (
          <Placed key={tile.key} x={(at % columns) * (cell + GAP)} y={Math.floor(at / columns) * row} epoch={epoch} style={{ width: cell }}>
            <Stop
              title={title} tile={tile} poster={poster} height={row} pad={pad} width={cell}
              last={at === titles.length - 1} dot={tile.poster ? brightest(tints.get(tile.poster)) : undefined}
            />
          </Placed>
        );
      })}
    </View>
  );
});

function Stop({ title, tile, poster, height, width, pad, last, dot }: {
  title: LibraryPersonTitle; tile: TitleTile; poster: number; height: number; width: number; pad: boolean; last: boolean; dot?: string;
}) {
  const { t } = useTranslation(["media", "search", "cards", "mue"]);
  const { styles } = useSkin();
  const open = useOpenTile();
  const aim = useAimTile();
  const role = title.role && title.role !== "Other" ? t(`media:role${title.role}` as "media:roleActor") : null;
  const words = width - poster - 18 - (pad ? 0 : 26);
  return (
    <View style={{ height }}>
      {/* Le trait relie un titre au suivant ; après le dernier, plus rien. */}
      {last && !pad ? null : <Animated.View style={[pad ? st.lineAcross : st.lineDown, styles.fill.line]} />}
      <Animated.View style={[st.dot, pad ? st.dotAcross : st.dotDown, styles.fill.key, dot ? { backgroundColor: dot } : null]} />
      <Press
        label={[tile.title, tile.year, role, tile.watched ? t("cards:status.watched") : null].filter(Boolean).join(", ")}
        onPressIn={() => aim(tile)} onPress={() => open(tile)} onLongPress={() => holdTile(tile)} holdLabel={t("cards:moreActions")} style={pad ? st.across : st.down}
      >
        <Picture source={tile.poster} name={tile.title} origin={originOf(tile)} style={{ width: poster }} />
        <View style={st.words}>
          {tile.year ? <GiantTitle size="page" lines={1} max={44} width={words}>{String(tile.year)}</GiantTitle> : null}
          <Txt kind="strong" lines={3} style={st.name}>{tile.title}</Txt>
          {role ? <Txt kind="note" tone="ink3" lines={1}>{role}</Txt> : null}
          {tile.watched ? <Tag tone="key" style={st.seen}>{t("search:watched")}</Tag> : null}
        </View>
      </Press>
    </View>
  );
}

const st = StyleSheet.create({
  lineDown: { position: "absolute", left: 5, top: 22, bottom: -16, width: 2 },
  lineAcross: { position: "absolute", left: 0, right: -GAP, top: 5, height: 2 },
  dot: { position: "absolute", left: 0, width: 12, height: 12, borderRadius: 6 },
  dotDown: { top: 14 },
  dotAcross: { top: 0 },
  down: { flexDirection: "row", gap: 18, paddingLeft: 26 },
  across: { flexDirection: "row", gap: 18, paddingTop: 34 },
  words: { flex: 1, paddingTop: 4 },
  name: { marginTop: 8 },
  seen: { marginTop: 8 },
});
