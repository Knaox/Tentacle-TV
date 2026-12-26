/**
 * Une ligne de Ma liste : l'affiche, le nom en grand, ce qu'il est, où l'on en est ; à droite, Lire. Glissée vers la droite
 * elle se lit, vers la gauche elle quitte la liste. Une tablette y ajoute le ruban du film, long comme il dure.
 */
import { memo, useCallback, useRef } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import type { WallRow } from "@tentacle-tv/core/generated/WallRow";
import { ColorRibbon, Divider, Gutter, Icon, Picture, Press, Progress, RoundButton, SwipeRow, Title, Txt, useKitSize } from "@/kit";
import { useSwipeRow } from "@/kit/motion";
import { aimPlayer, openPlayer } from "@/player/openPlayer";
import { SelectMark } from "@/components/catalog/SelectMark";
import { originOf, useAimTile } from "@/components/catalog/tile";
import { useWords } from "@/components/collection/useWords";

export interface TitleLineProps {
  tile: TitleTile;
  row?: WallRow;
  /** « 94 % pour vous », quand la liste est rangée ainsi. */
  match?: number | null;
  /** Les couleurs de son affiche, pour son ruban (tablette). */
  tints?: readonly string[];
  height: number;
  first: boolean;
  selected?: boolean;
  onOpen: (tile: TitleTile) => void;
  onHold?: (tile: TitleTile) => void;
  onRemove: (tile: TitleTile) => void;
}

export const TitleLine = memo(function TitleLine({ tile, row, match, tints, height, first, selected, onOpen, onHold, onRemove }: TitleLineProps) {
  const choosing = selected !== undefined;
  const playable = !tile.onDemand;
  const play = useCallback(() => openPlayer(tile.id), [tile.id]);
  const remove = useCallback(() => onRemove(tile), [onRemove, tile]);
  const swipe = useSwipeRow({ onLeft: remove, removesLeft: true, onRight: playable ? play : undefined, enabled: !choosing });
  const face = <Face tile={tile} row={row} match={match} tints={tints} selected={selected} onOpen={onOpen} onHold={onHold} onPlay={playable && !choosing ? play : undefined} />;
  return (
    <View style={{ height }}>
      <Gutter>{first ? null : <Divider />}</Gutter>
      <Gutter style={st.fill}>
        <SwipeRow swipe={swipe}><View style={[st.fill, { height: height - 1 }]}>{face}</View></SwipeRow>
      </Gutter>
    </View>
  );
});

type FaceProps = Omit<TitleLineProps, "height" | "first" | "onRemove"> & { onPlay?: () => void };

function Face({ tile, row, match, tints, selected, onOpen, onHold, onPlay }: FaceProps) {
  const { t } = useTranslation(["watchlist", "reco", "cards", "mue"]);
  const { pad } = useKitSize();
  const words = useWords();
  const picture = useRef<View>(null);
  const state = words(row?.state);
  const meta = (row?.meta ?? []).map(words).filter(Boolean);
  const going = row?.stage === "inProgress";
  const line = [...meta, pad ? null : state].filter(Boolean).join(", ");
  const matched = match != null ? t("reco:spotlightMatch", { match: Math.round(match) }) : null;
  const choosing = selected !== undefined;
  const aim = useAimTile();
  return (
    <View style={st.line}>
      <Press
        label={[tile.title, matched, line, pad ? state : null].filter(Boolean).join(", ")} state={choosing ? { selected } : undefined} scale={0.985}
        onPressIn={choosing ? undefined : () => aim(tile)} onPress={() => onOpen(tile)} onLongPress={onHold && !choosing ? () => onHold(tile) : undefined} holdLabel={t("cards:moreActions")} style={st.main}
      >
        <View>
          <Picture ref={picture} source={tile.poster} name={tile.title} radius={9} origin={choosing || tile.onDemand ? undefined : originOf(tile)} style={{ width: pad ? 66 : 58 }} />
          {choosing ? <SelectMark on={selected} radius={9} /> : null}
        </View>
        <View style={st.words}>
          <Title size="section" lines={pad ? 1 : 2}>{tile.title}</Title>
          <Txt kind="note" tone="ink3" lines={1} num style={st.note}>
            {matched ? `${matched}, ${line}` : line}
          </Txt>
          {pad ? (
            <View style={[st.ribbon, { width: `${Math.round((row?.share ?? 1) * 100)}%` }]}>
              <ColorRibbon colors={tints ?? NO_TINTS} height={10} />
              {going && row?.progress ? <View style={[st.reached, { left: `${Math.round(row.progress * 100)}%` }]} /> : null}
            </View>
          ) : going && row?.progress ? <Progress value={row.progress} style={st.progress} /> : null}
        </View>
      </Press>
      {pad ? <Txt kind="strong" num lines={1} style={st.state}>{state}</Txt> : null}
      {onPlay ? <RoundButton size={44} icon="play-fill" label={t(going ? "watchlist:resumeNamed" : "watchlist:playTitle", { title: tile.title })} onPressIn={() => aimPlayer(tile.id)} onPress={onPlay} /> : null}
      {tile.onDemand && !choosing ? <Icon name="clock-regular" size={20} tone="ink3" /> : null}
    </View>
  );
}

const NO_TINTS: string[] = [];

const st = StyleSheet.create({
  fill: { justifyContent: "center" },
  line: { flexDirection: "row", alignItems: "center", gap: 15 },
  main: { flex: 1, flexDirection: "row", alignItems: "center", gap: 15 },
  words: { flex: 1 },
  note: { marginTop: 3 },
  progress: { marginTop: 9, maxWidth: 150 },
  ribbon: { marginTop: 10 },
  // Où l'on en est, sur le ruban : un trait qui se voit sur toutes les couleurs.
  reached: { position: "absolute", top: -3, bottom: -3, width: 3, borderRadius: 1.5, backgroundColor: "#ffffff", boxShadow: "0px 0px 3px rgba(0, 0, 0, 0.6)" },
  state: { minWidth: 84, maxWidth: 170, textAlign: "right" },
});
