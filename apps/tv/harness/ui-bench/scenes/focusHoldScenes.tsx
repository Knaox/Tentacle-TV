import { useEffect, useState, type ReactElement } from "react";
import { Modal, StyleSheet, Text, View } from "react-native";
import { STATUS_ANCHOR_KEY, manageRowKey } from "@tentacle-tv/tv-core";
import { createFocusStore, type FocusStore } from "../../../src/platform/tvos/focus/focusStore";
import { PageHold } from "../../../src/redesign/focus/FocusAnchor";
import { FocusBindingProvider } from "../../../src/redesign/focus/focusBinding";
import { ListRow } from "../../../src/redesign/list/ListRow";
import { NavRail } from "../../../src/redesign/nav/NavRail";
import { ScreenSkeleton } from "../../../src/redesign/screens/overlays/ScreenSkeleton";
import { ParentalView } from "../../../src/redesign/screens/parental/ParentalView";
import { PinSetupView } from "../../../src/redesign/screens/pinSetup/PinSetupView";
import { ManageProfilesView } from "../../../src/redesign/screens/profiles/ManageProfilesView";
import { ProfilesView } from "../../../src/redesign/screens/profiles/ProfilesView";
import { RailSetupView } from "../../../src/redesign/screens/railSetup/RailSetupView";
import { StatusPanel } from "../../../src/redesign/screens/shared/StatusPanel";
import { fonts } from "../../../src/redesign/theme/tokens";
import { demoNav } from "../data/demo/demoNav";
import { manageList } from "../data/profilesModels";
import type { BenchScene } from "./types";

/**
 * QUI TIENT LE FOCUS quand une page n'a rien à viser — la preuve sur tvOS, avec
 * le vrai magasin de focus de l'app. Chaque page en attente est montée à son
 * tour, sans rien réclamer, et l'écran dit quelle clé porte le focus NATIF.
 * « aucun » : les flèches ne mèneraient nulle part, et Retour fermerait l'app.
 *
 * Le témoin, un panneau qui renonce à son ancre, doit dire « aucun » : sinon la
 * mesure ne prouve rien. À photographier avec `--focus=none`.
 */

const styles = StyleSheet.create({
  root: { flex: 1, backgroundColor: "#120a1e" },
  table: { padding: 90, gap: 16 },
  line: { ...fonts.semibold, fontSize: 34, lineHeight: 48 },
  sheet: { position: "absolute", right: 60, top: 200, width: 700 },
});

const LISTED = manageList();
const NOBODY = manageList({ canCreateGuest: false, canInvite: false, rows: LISTED.kind === "list" ? LISTED.rows.map((row) => ({ ...row, opens: false, action: null })) : [] });
const PANEL = <StatusPanel kind="empty" title="Rien à montrer" message="Une page sans bouton." />;

interface Step {
  label: string;
  /** Ce qui doit tenir le focus à la fin ; `null` : personne. */
  expected: string | null;
  /** La page, puis ce qu'elle devient en route. */
  first: ReactElement;
  then?: ReactElement;
  /** Ce que l'entrée de l'écran réclame, d'abord et ensuite. */
  claims?: [string | null, string | null];
}

const rail = (page: ReactElement | null) => (
  <View style={StyleSheet.absoluteFill}>
    {page}
    <NavRail {...demoNav("Home", { expanded: true })} />
  </View>
);
const sheet = (page: ReactElement) => (
  <View style={StyleSheet.absoluteFill}>
    {page}
    <Modal visible transparent animationType="none"><View style={styles.sheet}><ListRow focusKey="sheet:row" title="Une ligne du volet" /></View></Modal>
  </View>
);

const STEPS: readonly Step[] = [
  { label: "témoin : un panneau sans ancre", expected: null, first: <PageHold anchored={false}><StatusPanel kind="loading" title="…" /></PageHold> },
  { label: "Gérer les profils, chargement", expected: STATUS_ANCHOR_KEY, first: <ManageProfilesView model={{ kind: "loading" }} /> },
  { label: "Contrôle parental, chargement", expected: STATUS_ANCHOR_KEY, first: <ParentalView model={{ kind: "loading" }} /> },
  { label: "« Qui regarde ? », chargement", expected: STATUS_ANCHOR_KEY, first: <ProfilesView model={{ kind: "loading", label: "…" }} /> },
  { label: "Préconfiguration, attente", expected: STATUS_ANCHOR_KEY, first: <RailSetupView model={{ kind: "waiting" }} /> },
  { label: "Code PIN conseillé, attente", expected: STATUS_ANCHOR_KEY, first: <PinSetupView model={{ kind: "waiting" }} /> },
  { label: "Silhouette d'un écran sans barre", expected: STATUS_ANCHOR_KEY, first: <ScreenSkeleton /> },
  { label: "Gérer les profils, aucun geste", expected: STATUS_ANCHOR_KEY, first: <ManageProfilesView model={NOBODY} /> },
  { label: "chargement, puis la liste", expected: manageRowKey(1), first: <ManageProfilesView model={{ kind: "loading" }} />, then: <ManageProfilesView model={LISTED} />, claims: [STATUS_ANCHOR_KEY, manageRowKey(1)] },
  { label: "barre ouverte, puis un panneau sans bouton", expected: "nav:Home", first: rail(null), then: rail(PANEL), claims: ["nav:Home", null] },
  { label: "volet ouvert, puis un panneau sans bouton", expected: "sheet:row", first: sheet(<View />), then: sheet(PANEL) },
];
const FIRST_MS = 900;
const THEN_MS = 700;

function FocusTour() {
  const [step, setStep] = useState(0);
  const [found, setFound] = useState<string[]>([]);
  const done = step >= STEPS.length;
  return (
    <View style={styles.root}>
      {done ? null : (
        <Played
          key={step}
          step={STEPS[step]}
          onDone={(key) => {
            setFound((all) => [...all, key ?? "aucun"]);
            setStep(step + 1);
          }}
        />
      )}
      {done ? (
        <View style={styles.table}>
          {STEPS.map(({ label, expected }, index) => {
            const right = found[index] === (expected ?? "aucun");
            return <Text key={label} style={[styles.line, { color: right ? "#7fe0a0" : "#ff7f7f" }]}>{`${right ? "✓" : "✗"}  ${label}  →  ${found[index]}`}</Text>;
          })}
        </View>
      ) : null}
    </View>
  );
}

function Played({ step, onDone }: { step: Step; onDone: (key: string | null) => void }) {
  const [store] = useState<FocusStore>(createFocusStore);
  const [late, setLate] = useState(false);
  const claim = step.claims?.[late ? 1 : 0] ?? null;
  useEffect(() => (claim ? store.claim(claim) : undefined), [claim, store]);
  useEffect(() => {
    const timers = [
      setTimeout(() => setLate(true), FIRST_MS),
      setTimeout(() => onDone(store.focusedKey()), FIRST_MS + (step.then ? THEN_MS : 0)),
    ];
    return () => timers.forEach(clearTimeout);
    // Une étape se joue une fois, à son montage.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  return <FocusBindingProvider bind={store.binder}>{late && step.then ? step.then : step.first}</FocusBindingProvider>;
}

export const FOCUS_HOLD_SCENES: BenchScene[] = [
  { id: "focus/sans-cible", group: "Focus", label: "Qui tient le focus quand rien n'est à viser", settleMs: STEPS.length * (FIRST_MS + 150) + 3 * THEN_MS + 1500, render: () => <FocusTour /> },
];
