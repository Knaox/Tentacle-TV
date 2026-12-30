import { useEffect, useRef, useState, type ReactElement } from "react";
import { StyleSheet, Text, TextInput, View } from "react-native";
import { PROFILES_MANAGE_KEY, PROFILES_STAY_KEY, STATUS_ANCHOR_KEY, profileTileKey } from "@tentacle-tv/tv-core";
import { createFocusStore, type FocusStore } from "../../../src/platform/tvos/focus/focusStore";
import { useProfilesFocus, useProfilesGroups } from "../../../src/platform/tvos/screens/profiles";
import { PillButton } from "../../../src/redesign/controls/PillButton";
import { FocusBindingProvider } from "../../../src/redesign/focus/focusBinding";
import { ProfilesView } from "../../../src/redesign/screens/profiles/ProfilesView";
import { fonts } from "../../../src/redesign/theme/tokens";
import { picker } from "../data/profilesModels";
import type { BenchScene } from "./types";

/**
 * L'ENTRÉE de « Qui regarde ? », en focus natif : où tvOS pose le focus quand la
 * rangée remplace ce qui le tenait. Jamais sur « Ne plus proposer à l'ouverture »
 * — un OK de trop la cocherait, et la page ne se montrerait plus au lancement.
 * Chaque ligne dit les prises de focus dans l'ordre, et leur heure depuis la
 * rangée ; les deux témoins gardent l'ancien câblage, la réclamation seule. À
 * photographier avec `--focus=none`.
 */

interface Step {
  label: string;
  /** Ce qui tient le focus avant la rangée, et sa clé. */
  before: ReactElement;
  held: string;
  row: ReactElement;
  entry: string;
  /** Les prises attendues ; sans : l'entrée, et rien avant elle. */
  expected?: readonly string[];
  /** L'ancien câblage : l'entrée se réclame après coup — ou, `lost`, la réclamation se perd. */
  old?: "claimed" | "lost";
  /** Ce que la plateforme (300 ms) ou l'utilisateur (1 s) vise ensuite. */
  then?: { key: string; at: number };
  /** Le temps laissé à ce qui précède. */
  beforeMs?: number;
}

const loading = <ProfilesView model={{ kind: "loading", label: "Chargement des profils…" }} />;
const railButton = <View style={{ position: "absolute", left: 48, top: 884 }}><PillButton label="Changer de profil" focusKey="nav:SwitchProfile" /></View>;
const row = (canManage: boolean, entry = 0) => <ProfilesView model={picker(3, { canManage, entry })} />;

/** Le clavier système, ouvert puis refermé : ce qu'un jumelage par mot de passe laisse derrière lui. */
function Typed() {
  const field = useRef<TextInput>(null);
  useEffect(() => {
    const open = setTimeout(() => field.current?.focus(), 200);
    const close = setTimeout(() => field.current?.blur(), 1500);
    return () => [open, close].forEach(clearTimeout);
  }, []);
  return <View style={StyleSheet.absoluteFill}>{railButton}<TextInput ref={field} style={styles.input} /></View>;
}

const FIRST = profileTileKey(0);
const SECOND = profileTileKey(1);
const RAIL = "nav:SwitchProfile";
const STEPS: readonly Step[] = [
  { label: "témoin : réclamée après coup", before: loading, held: STATUS_ANCHOR_KEY, row: row(false), entry: FIRST, old: "claimed", expected: [PROFILES_STAY_KEY, FIRST] },
  { label: "témoin : réclamation perdue", before: railButton, held: RAIL, row: row(false), entry: FIRST, old: "lost", expected: [PROFILES_STAY_KEY] },
  { label: "chargement, puis la rangée", before: loading, held: STATUS_ANCHOR_KEY, row: row(false), entry: FIRST },
  { label: "chargement bref", before: loading, held: STATUS_ANCHOR_KEY, row: row(false), entry: FIRST, beforeMs: 60 },
  { label: "chargement, qui gère", before: loading, held: STATUS_ANCHOR_KEY, row: row(true), entry: FIRST },
  { label: "depuis la barre", before: railButton, held: RAIL, row: row(false), entry: FIRST },
  { label: "depuis la barre, sur le deuxième", before: railButton, held: RAIL, row: row(false, 1), entry: SECOND },
  { label: "après le clavier système", before: <Typed />, held: RAIL, row: row(false), entry: FIRST, beforeMs: 3200 },
  { label: "de retour de la gestion", before: loading, held: STATUS_ANCHOR_KEY, row: row(true), entry: PROFILES_MANAGE_KEY },
  { label: "la case visée à 300 ms : refusée", before: railButton, held: RAIL, row: row(false), entry: FIRST, then: { key: PROFILES_STAY_KEY, at: 300 } },
  { label: "la case visée à 1 000 ms : atteinte", before: railButton, held: RAIL, row: row(false), entry: FIRST, then: { key: PROFILES_STAY_KEY, at: 1000 }, expected: [FIRST, PROFILES_STAY_KEY] },
];
const BEFORE_MS = 900;
const ROW_MS = 1400;

function EntryTour() {
  const [seen, setSeen] = useState<string[][]>([]);
  const step = STEPS[seen.length];
  if (step) return <Played key={seen.length} step={step} onDone={(taken) => setSeen((all) => [...all, taken])} />;
  return (
    <View style={styles.table}>
      {STEPS.map(({ label, entry, expected = [entry] }, index) => {
        const right = seen[index].map((taken) => taken.split(" ")[0]).join() === expected.join();
        return <Text key={label} style={[styles.line, { color: right ? "#7fe0a0" : "#ff7f7f" }]}>{`${right ? "✓" : "✗"}  ${label}  →  ${seen[index].join("  ·  ") || "aucun"}`}</Text>;
      })}
    </View>
  );
}

function Played({ step, onDone }: { step: Step; onDone: (taken: string[]) => void }) {
  const [store] = useState<FocusStore>(createFocusStore);
  const [shown, setShown] = useState(false);
  const entryKey = shown ? step.entry : step.held;
  useProfilesGroups(store);
  useProfilesFocus(store, { entryKey: step.old ? null : entryKey });
  const late = step.old && !(shown && step.old === "lost") ? entryKey : null;
  useEffect(() => (late ? store.claim(late) : undefined), [late, store]);
  useEffect(() => {
    const start = step.beforeMs ?? BEFORE_MS;
    const taken: string[] = [];
    let since = 0;
    const stop = store.subscribe((key, focused) => {
      if (focused && since) taken.push(`${key} ${Date.now() - since}`);
    });
    const timers = [
      setTimeout(() => {
        since = Date.now();
        setShown(true);
      }, start),
      setTimeout(() => step.then && store.focusNow(step.then.key), start + (step.then?.at ?? 0)),
      setTimeout(() => onDone(taken), start + ROW_MS),
    ];
    return () => {
      stop();
      timers.forEach(clearTimeout);
    };
    // Une étape se joue une fois, à son montage.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  return <FocusBindingProvider bind={store.binder}>{shown ? step.row : step.before}</FocusBindingProvider>;
}

const styles = StyleSheet.create({
  table: { flex: 1, backgroundColor: "#120a1e", padding: 90, gap: 18 },
  line: { ...fonts.semibold, fontSize: 30, lineHeight: 44 },
  input: { position: "absolute", left: 200, top: 200, width: 400, height: 60, opacity: 0 },
});

const TOTAL_MS = STEPS.reduce((sum, { beforeMs = BEFORE_MS }) => sum + beforeMs + ROW_MS + 200, 0);

export const PROFILES_ENTRY_SCENES: BenchScene[] = [
  { id: "focus/qui-regarde", group: "Focus", label: "« Qui regarde ? » : où le focus entre", settleMs: TOTAL_MS + 3000, render: () => <EntryTour /> },
];
