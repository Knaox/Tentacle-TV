/** Le meilleur résultat : l'affiche (ou le visage), ce que c'est, pourquoi il répond, et le lire. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { SearchTop } from "@tentacle-tv/core/generated/SearchTop";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import { originOf, useAimTile } from "@/components/catalog/tile";
import { useWords } from "@/components/collection/useWords";
import { Button, Face, Icon, Picture, PictureProgress, Press, RoundButton, SeenMark, Title, Txt, useKitSize, useSkin } from "@/kit";
import { aimPlayer, openPlayer } from "@/player/openPlayer";

interface BestResultProps {
  top: SearchTop;
  /** Les saisons qui manquent à cette série, à demander. */
  gap?: { count: number; open: () => void } | null;
  onOpen: (tile: TitleTile) => void;
  onHold?: (tile: TitleTile) => void;
  onPerson: (id: string) => void;
  onPlay: () => void;
}

export const BestResult = memo(function BestResult({ top, gap, onOpen, onHold, onPerson, onPlay }: BestResultProps) {
  const { t } = useTranslation(["search", "requests", "cards"]);
  const { styles } = useSkin();
  const { pad } = useKitSize();
  const words = useWords();
  const { line, tile, person } = top;
  const meta = [...line.meta, line.metaTail].map(words).filter(Boolean).join(", ");
  const reason = words(line.reason);
  const { playId } = line;
  const face = pad ? 120 : 96;
  const aim = useAimTile();
  const open = () => (person ? onPerson(person.id) : tile ? onOpen(tile) : undefined);
  return (
    <Animated.View style={[st.best, pad && st.wide, styles.fill.bg1]}>
      <Press
        label={[t("search:topResult"), line.title, meta, reason].filter(Boolean).join(", ")} scale={0.985} onPressIn={() => tile && !person && aim(tile)} onPress={open} style={st.main}
        onLongPress={tile && onHold ? () => onHold(tile) : undefined} holdLabel={t("cards:moreActions")}
      >
        {person ? <Face picture={person.photo} name={person.name} size={face} /> : (
          <Picture source={tile?.poster} name={line.title} radius={12} origin={tile ? originOf(tile) : undefined} style={{ width: face }}>
            {tile?.watched ? <SeenMark /> : null}
            {tile?.progress ? <PictureProgress value={tile.progress} /> : null}
          </Picture>
        )}
        <View style={st.words}>
          <Txt kind="note" tone="ink3">{t("search:topResult")}</Txt>
          <Title size="card" lines={3}>{line.title}</Title>
          <Txt kind="note" tone="ink2" lines={2} num>{meta}</Txt>
          {reason ? <Txt kind="note" tone="key" lines={1}>{reason}</Txt> : null}
          {gap ? <Button size="small" icon="plus-bold" onPress={gap.open} style={st.gap}>{t("requests:missingSeasons", { count: gap.count })}</Button> : null}
        </View>
      </Press>
      {playId ? (
        <RoundButton
          kind="action" icon="play-fill" label={t(tile?.progress ? "search:resume" : "search:play")}
          onPressIn={() => aimPlayer(playId)} onPress={() => { onPlay(); openPlayer(playId); }}
        />
      ) : <Icon name="caret_right-bold" size={14} tone="ink3" />}
    </Animated.View>
  );
});

const st = StyleSheet.create({
  best: { flexDirection: "row", alignItems: "center", gap: 12, padding: 14, paddingRight: 16, borderRadius: 24, borderCurve: "continuous" },
  wide: { maxWidth: 640, padding: 18 },
  main: { flex: 1, flexDirection: "row", alignItems: "center", gap: 16 },
  words: { flex: 1, gap: 4 },
  gap: { alignSelf: "flex-start", marginTop: 6 },
});
