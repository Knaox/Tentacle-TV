/**
 * La file à venir : ce qu'on a ajouté soi-même, la suite de ce qui joue, puis les suggestions. Elle se range à la poignée,
 * même longue de mille titres : seules les lignes qu'on voit existent. Dans une feuille au téléphone, à côté ou sous la
 * pochette sur tablette.
 */
import { memo, useCallback, useMemo, useState } from "react";
import { AccessibilityInfo, StyleSheet, View } from "react-native";
import { useSharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { OctaveQueueRow } from "@tentacle-tv/core/generated/octave/OctaveQueueRow";
import { OptionRow, TextLink, Title, Txt, useKitSize, useSettledColor } from "@/kit";
import { NoPull } from "@/kit/navigation";
import { Sheet, SheetBody, SheetGuard, toast, useSheetScroll } from "@/kit/shell";
import { ReorderList, type ReorderSlot } from "../../reorder/ReorderList";
import { music } from "../music";
import { ENTRY_HEIGHT, QueueEntry } from "./QueueEntry";
import { queueLines, type QueueLine, type QueuePart } from "./queueRows";
import { useQueueRows } from "./useQueueRows";

const keyOf = (line: QueueLine) => line.key;
const SCROLL = { showsVerticalScrollIndicator: false } as const;

export const QueuePanel = memo(function QueuePanel({ inSheet = false }: { inSheet?: boolean }) {
  const { t } = useTranslation("music");
  const { t: tLists } = useTranslation("musicLists");
  const rows = useQueueRows();
  const file = useMemo(() => queueLines(rows), [rows]);
  const contextKey = rows?.contextTitleKey ?? "queue.fromContext";
  const [held, setHeld] = useState<OctaveQueueRow | null>(null);
  const scrollY = useSharedValue(0);
  const onSheetScroll = useSheetScroll();
  const lifted = useSettledColor(inSheet ? "bg3" : "bg2");

  const onMove = useCallback((from: number, to: number) => {
    const move = file.moveOf(from, to);
    if (move) music.move(move.uid, move.toIndex);
  }, [file]);
  const announce = useCallback((from: number, to: number) => {
    const line = file.lines[from];
    if (line?.kind === "entry") AccessibilityInfo.announceForAccessibility(tLists("moved", { title: line.entry.title, position: to - file.bounds(from).min + 1 }));
  }, [file, tLists]);
  const renderRow = useCallback((line: QueueLine, _index: number, slot: ReorderSlot) => (
    line.kind === "head" ? <PartHead part={line.part} contextKey={contextKey} /> : <QueueEntry entry={line.entry} slot={slot} onHold={setHeld} />
  ), [contextKey]);
  const close = () => setHeld(null);

  return (
    <View style={st.panel}>
      <Title size="section">{t("queue.upNext")}</Title>
      {rows && file.lines.length === 0 ? <Txt kind="note" tone="ink2" style={st.none}>{t("queue.empty")}</Txt> : null}
      {file.lines.length > 0 ? (
        <NoPull style={st.list}>
          <ReorderList
            data={file.lines} keyOf={keyOf} rowHeight={ENTRY_HEIGHT} renderRow={renderRow} onMove={onMove} bounds={file.bounds} onStepped={announce}
            scrollY={scrollY} onScroll={inSheet ? onSheetScroll : undefined} guard={inSheet ? SheetGuard : undefined} scrollProps={SCROLL} liftedBackground={lifted}
          />
        </NoPull>
      ) : null}
      <Sheet visible={held !== null} onClose={close} label={held?.title}>{held ? <EntryMenu entry={held} onDone={close} /> : null}</Sheet>
    </View>
  );
});

/** Le titre d'une part. « Effacer » ne vide que ce qu'on a ajouté soi-même : la suite reste. */
function PartHead({ part, contextKey }: { part: QueuePart; contextKey: string }) {
  const { t } = useTranslation("music");
  const clear = () => {
    music.clearQueue();
    toast({ text: t("listening.cleared"), icon: "queue-regular" });
  };
  return (
    <View style={st.head}>
      <Txt kind="caption" tone="ink2" lines={1} accessibilityRole="header" style={st.name}>
        {t(part === "user" ? "queue.userQueue" : part === "suggested" ? "suggestions.continuous.heading" : contextKey)}
      </Txt>
      {part === "user" ? <TextLink label={t("queue.clearLabel")} onPress={clear}>{t("queue.clear")}</TextLink> : null}
    </View>
  );
}

function EntryMenu({ entry, onDone }: { entry: OctaveQueueRow; onDone: () => void }) {
  const { t } = useTranslation("music");
  const then = (act: () => void) => () => {
    onDone();
    act();
  };
  return (
    <SheetBody>
      <Title size="item" lines={2}>{entry.title}</Title>
      <Txt kind="note" tone="ink2" lines={1} style={st.artist}>{entry.artist}</Txt>
      <OptionRow icon="play-fill" title={t("listening.playNow")} onPress={then(() => music.jumpTo(entry.uid))} />
      <OptionRow icon="trash-regular" title={t("queue.remove")} onPress={then(() => music.remove(entry.uid))} />
    </SheetBody>
  );
}

/** Dans une feuille, la liste prend une hauteur sûre : elle défile dedans. */
export const QueueSheet = memo(function QueueSheet() {
  const { pad, height } = useKitSize();
  return <View style={[st.sheet, { height: Math.round(height * (pad ? 0.68 : 0.74)) }]}><QueuePanel inSheet /></View>;
});

const st = StyleSheet.create({
  panel: { flex: 1 },
  list: { flex: 1, marginTop: 2 },
  none: { marginTop: 10 },
  head: { height: ENTRY_HEIGHT, flexDirection: "row", alignItems: "flex-end", gap: 12, paddingBottom: 8 },
  name: { flex: 1 },
  artist: { marginTop: 4, marginBottom: 8 },
  sheet: { paddingTop: 16, paddingHorizontal: 20, paddingBottom: 8 },
});
