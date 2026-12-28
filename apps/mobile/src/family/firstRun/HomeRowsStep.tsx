/** Les rangées de l'accueil du compte : on les range à la poignée, on en éteint. Le moteur les garde (`homeRowsSave`). */
import { memo, useCallback } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreGesture, useCoreQuery } from "@tentacle-tv/api-client";
import type { HomeRowEntry } from "@tentacle-tv/core/generated/HomeRowEntry";
import { Bone, Lines, OrderRow, SwitchRow, Txt } from "@/kit";
import { useRefused } from "@/me/parts/useRefused";
import { useDragOrder, useDragOrderRow, type DragOrder } from "@/kit/motion";

/** Le nom d'une rangée tient sur deux lignes sans être rogné. Toutes de la même hauteur : la poignée compte dessus. */
const HEIGHT = 66;
const NONE: HomeRowEntry[] = [];

export function HomeRowsStep() {
  const { t, i18n } = useTranslation(["familyMobile", "common", "reco", "preferences"]);
  const lang = i18n.language;
  const editor = useCoreQuery({ domain: "accounts", type: "homeRowsEditor", lang } as const);
  const rows = editor.data ?? NONE;
  const { run } = useCoreGesture({
    ask: (next: HomeRowEntry[]) => ({ domain: "accounts", type: "homeRowsSave", visible: next.map(({ key, enabled }) => ({ key, enabled })), lang }),
    show: (next, cache) => cache.patch({ domain: "accounts", type: "homeRowsEditor", lang }, () => next),
    // Refusé, la ligne revient à sa place : sans un mot, on croyait l'interrupteur mort.
    refused: useRefused(),
  });
  const move = useCallback((from: number, to: number) => {
    const next = [...rows];
    next.splice(to, 0, ...next.splice(from, 1));
    void run(next);
  }, [rows, run]);
  const turn = useCallback((key: string, enabled: boolean) => void run(rows.map((row) => (row.key === key ? { ...row, enabled } : row))), [rows, run]);
  const order = useDragOrder({ count: rows.length, rowHeight: HEIGHT, onMove: move });

  if (editor.status === "refused") return <Txt tone="ink3">{t("familyMobile:firstRun.homeUnavailable")}</Txt>;
  if (!editor.data) return <View style={st.waiting}>{[0, 1, 2, 3].map((i) => <Bone key={i} height={HEIGHT - 12} rank={i} />)}</View>;
  return <Lines>{rows.map((row, i) => <HomeRow key={row.key} row={row} index={i} order={order} onTurn={turn} onNudge={move} count={rows.length} />)}</Lines>;
}

interface HomeRowProps {
  row: HomeRowEntry;
  index: number;
  count: number;
  order: DragOrder;
  onTurn: (key: string, enabled: boolean) => void;
  onNudge: (from: number, to: number) => void;
}

const HomeRow = memo(function HomeRow({ row, index, count, order, onTurn, onNudge }: HomeRowProps) {
  const { t } = useTranslation(["preferences", "common", "reco"]);
  const drag = useDragOrderRow(order, index);
  const title = row.title ?? t(row.labelKey, row.paramName ? { [row.paramName]: row.paramValue ?? "" } : undefined);
  const nudge = (by: -1 | 1) => { if (index + by >= 0 && index + by < count) onNudge(index, index + by); };
  return (
    <OrderRow
      drag={drag} lifted={order.lifted === index} handleLabel={title} onNudge={nudge}
      nudgeLabels={{ up: t("preferences:persoRowMoveUp"), down: t("preferences:persoRowMoveDown") }}
    >
      <View style={st.row}><SwitchRow title={title} on={row.enabled} onChange={(on) => onTurn(row.key, on)} /></View>
    </OrderRow>
  );
});

const st = StyleSheet.create({
  waiting: { gap: 12 },
  row: { height: HEIGHT, justifyContent: "center" },
});
