/**
 * LE CALENDRIER : une période que l'extension nomme, ses voisines, et ses jours, que le moteur a rangés (`days`). Trois
 * façons de le lire : la semaine (sept jours en bande et leur fil ; sept colonnes sur une tablette couchée), le fil des
 * jours, et le mois en affiches. D'une période à l'autre, on glisse : les voisines sont lues d'avance, celle qu'on a vue est
 * gardée, et rien n'y dépend du réseau.
 */
import { memo, useCallback, useEffect, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreScreenActive } from "@tentacle-tv/api-client";
import { Button, RoundButton, Title, useKitSize } from "@/kit";
import { useViewScope, useWanted } from "../act/ViewScope";
import type { NodeOf, ViewCalendarDay, ViewCalendarEvent, ViewDocument, ViewNode } from "../types";
import { usePane } from "../view/paneStore";
import { CalendarPeriod, WaitingPeriod } from "./CalendarPeriod";
import { PeriodPager } from "./PeriodPager";

/** Un jour et ses sorties, prêts à dessiner. */
export interface Day extends ViewCalendarDay { list: ViewCalendarEvent[] }
type Calendar = NodeOf<"calendar">;

/** Le temps de laisser passer l'arrivée de la page avant de lire ses voisines. */
const CALM_MS = 350;

/** L'extension dit elle-même que la période est vide : l'app ne le redit pas au-dessus d'elle. */
const saysEmpty = (doc: ViewDocument | null): boolean => doc?.body.some(({ kind }) => kind === "empty") ?? false;

/** Le calendrier d'une vue voisine : le même nœud, une autre période. */
function calendarOf(doc: ViewDocument | null, param: string): Calendar | null {
  const search = (nodes: readonly ViewNode[]): Calendar | null => {
    for (const node of nodes) {
      if (node.kind === "calendar" && node.param === param) return node;
      const inside = "children" in node ? search(node.children) : null;
      if (inside) return inside;
    }
    return null;
  };
  return doc ? search(doc.body) : null;
}

export const CalendarNode = memo(function CalendarNode({ node, at }: { node: Calendar; at: string }) {
  const { t } = useTranslation("extensionViews");
  const { pane, restate, latest, peek, alias, warm } = useViewScope();
  const { pad } = useKitSize();
  const { param } = node;
  const value = useWanted(param, node.value) ?? node.value;
  const [open, setOpen] = useState(false);
  // Une voisine vient d'arriver : ses jours remplacent sa silhouette.
  usePane(pane, (now) => now.warmed);
  const docOf = (period: string) => (period === node.value ? latest() : peek({ [param]: period }));
  const of = (period: string): Calendar | null => (period === node.value ? node : calendarOf(docOf(period), param));
  const shown = of(value);
  const { title, prev, next, today } = shown ?? { ...node, prev: null, next: null };

  // Deux d'avance du côté où l'on va, une derrière. Quittée ou recouverte, la page ne lit rien.
  const active = useCoreScreenActive();
  const was = useRef(value);
  const way = useRef<"prev" | "next">("next");
  if (was.current !== value) { way.current = value > was.current ? "next" : "prev"; was.current = value; }
  const ahead = shown?.[way.current] ?? null;
  const further = ahead ? of(ahead)?.[way.current] ?? null : null;
  useEffect(() => {
    if (!active) return undefined;
    const timer = setTimeout(() => [ahead, way.current === "next" ? prev : next, further].forEach((period) => { if (period) warm({ [param]: period }); }), CALM_MS);
    return () => clearTimeout(timer);
  }, [active, ahead, prev, next, further, param, warm]);

  // Une fois relue, la période montrée se retrouve par son nom, même ouverte sans lui.
  useEffect(() => { alias({ [param]: node.value }); }, [node, param, alias]);

  const go = useCallback((period: string) => { setOpen(false); restate({ [param]: period }); }, [restate, param]);
  const several = prev !== null || next !== null || !shown;
  return (
    <View>
      <View style={[st.head, !pad && st.steady]}>
        <Title size="card" lines={2} style={st.title}>{title.charAt(0).toUpperCase() + title.slice(1)}</Title>
        {today && today !== value && shown && !shown.days?.some(({ when, inside }) => when === "today" && inside) ? <Button size="small" onPress={() => go(today)}>{t("today")}</Button> : null}
        {several ? (
          <>
            <RoundButton size={40} icon="caret_left-bold" label={t("previousPeriod")} disabled={prev === null} onPress={() => prev && go(prev)} />
            <RoundButton size={40} icon="caret_right-bold" label={t("nextPeriod")} disabled={next === null} onPress={() => next && go(next)} />
          </>
        ) : null}
      </View>
      {several ? (
        <PeriodPager
          key={node.mode} value={value} prev={prev} next={next} onPick={go} slides={!open}
          render={(period) => { const one = of(period); return one ? <CalendarPeriod node={one} at={at} hushed={saysEmpty(docOf(period))} onUnfold={setOpen} /> : <WaitingPeriod mode={node.mode} />; }}
        />
      ) : <CalendarPeriod node={node} at={at} hushed={saysEmpty(latest())} />}
    </View>
  );
});

const st = StyleSheet.create({
  head: { flexDirection: "row", alignItems: "center", gap: 8, marginBottom: 14 },
  // Deux lignes, toujours : « Aujourd'hui » qui paraît serrait le titre, et tout le mois descendait d'un cran.
  steady: { minHeight: 76 },
  title: { flex: 1 },
});
