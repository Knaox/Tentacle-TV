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
import { Sheet, SheetBody, SheetGuard, toast, useSheetFoot, useSheetScroll } from "@/kit/shell";
import { ReorderList, type ReorderSlot } from "../../reorder/ReorderList";
import { music } from "../music";
import { ENTRY_HEIGHT, ENTRY_INSET, QueueEntry } from "./QueueEntry";
import { dropOf, type QueueLine, type QueuePart } from "./queueRows";
import { useHeldFile } from "./useHeldFile";
import { useQueueRows } from "./useQueueRows";

const keyOf = (line: QueueLine) => line.key;

/** « À suivre » : il défile avec la file. Le titre de la première part, haut comme une ligne, remonte sous lui. */
const HEAD = { height: 46, over: 22 } as const;
/** Dans une feuille : ses marges, et la place d'un état vide. */
const SHEET = { top: 14, least: 120 } as const;

/**
 * `tallest` : dans une feuille, la hauteur du contenu sans dépasser celle-ci ; la liste défile dedans. Sinon, toute la place.
 * `foot` : ce que la fin de la file laisse sous elle, quand elle va jusqu'au bord de l'écran ; dans une feuille, c'est elle qui le dit.
 */
export const QueuePanel = memo(function QueuePanel({ tallest, foot = 0 }: { tallest?: number; foot?: number }) {
  const inSheet = tallest !== undefined;
  const { t } = useTranslation("music");
  const { t: tLists } = useTranslation("musicLists");
  const rows = useQueueRows();
  const contextKey = rows?.contextTitleKey ?? "queue.fromContext";
  const [held, setHeld] = useState<OctaveQueueRow | null>(null);
  const scrollY = useSharedValue(0);
  const { file, lead, grip, today } = useHeldFile(rows, () => (scrollY.value - HEAD.height + HEAD.over) / ENTRY_HEIGHT);
  const live = useMemo(() => ({ lead, grip }), [lead, grip]);
  const swipe = useCallback((on: boolean) => { if (on) grip.take("swipe"); else grip.leave("swipe"); }, [grip]);
  const onSheetScroll = useSheetScroll();
  const sheetFoot = useSheetFoot();
  const under = inSheet ? sheetFoot : foot;
  const scroll = useMemo(() => ({ showsVerticalScrollIndicator: false, contentContainerStyle: { paddingBottom: under } }), [under]);
  const lifted = useSettledColor(inSheet ? "bg3" : "bg2");

  const onMove = useCallback((from: number, to: number) => {
    const move = dropOf(file, today(), from, to);
    if (move) music.move(move.uid, move.toIndex);
  }, [file, today]);
  const announce = useCallback((from: number, to: number) => {
    const line = file.lines[from];
    if (line?.kind === "entry") AccessibilityInfo.announceForAccessibility(tLists("moved", { title: line.entry.title, position: to - file.bounds(from).min + 1 }));
  }, [file, tLists]);
  const renderRow = useCallback((line: QueueLine, _index: number, slot: ReorderSlot) => (
    line.kind === "head" ? <PartHead part={line.part} contextKey={contextKey} /> : <QueueEntry entry={line.entry} slot={slot} onHold={setHeld} onSwipe={swipe} />
  ), [contextKey, swipe]);
  const close = () => setHeld(null);
  const title = <View style={[st.title, file.lines.length > 0 && st.over]}><Title size="section">{t("queue.upNext")}</Title></View>;
  const height = inSheet ? Math.min(tallest, Math.max(SHEET.least, SHEET.top + HEAD.height - HEAD.over + file.lines.length * ENTRY_HEIGHT + sheetFoot)) : undefined;

  return (
    <View style={inSheet ? [st.sheet, { height }] : st.panel}>
      {file.lines.length === 0 ? <>{title}{rows ? <Txt kind="note" tone="ink2">{t("queue.empty")}</Txt> : null}</> : (
        <NoPull style={[st.panel, st.list]}>
          <ReorderList
            header={title} data={file.lines} keyOf={keyOf} rowHeight={ENTRY_HEIGHT} renderRow={renderRow} onMove={onMove} bounds={file.bounds} onStepped={announce}
            scrollY={scrollY} onScroll={inSheet ? onSheetScroll : undefined} guard={inSheet ? SheetGuard : undefined} scrollProps={scroll} liftedBackground={lifted} live={live}
          />
        </NoPull>
      )}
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

/** La même, dans une feuille. */
export const QueueSheet = memo(function QueueSheet() {
  const { pad, height } = useKitSize();
  return <QueuePanel tallest={Math.round(height * (pad ? 0.68 : 0.76))} />;
});

const st = StyleSheet.create({
  panel: { flex: 1 },
  /** Les lignes gardent la marge que la liste a prise. */
  list: { marginHorizontal: -ENTRY_INSET },
  title: { height: HEAD.height },
  over: { marginBottom: -HEAD.over, paddingHorizontal: ENTRY_INSET },
  head: { height: ENTRY_HEIGHT, paddingHorizontal: ENTRY_INSET, flexDirection: "row", alignItems: "flex-end", gap: 12, paddingBottom: 8 },
  name: { flex: 1 },
  artist: { marginTop: 4, marginBottom: 8 },
  sheet: { paddingTop: SHEET.top, paddingHorizontal: 20 },
});
