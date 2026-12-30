import { useState } from "react";
import { StyleSheet, View } from "react-native";
import { RAIL_SETUP_CONTINUE_KEY, RAIL_SETUP_SKIP_KEY, railSetupApplyTileKey, railSetupRowKey, toggleRailSetupTarget } from "@tentacle-tv/tv-core";
import { NavEntryMenu } from "../../../../src/redesign/nav/NavEntryMenu";
import { HomeView } from "../../../../src/redesign/screens/home/HomeView";
import { RailSetupView, type RailSetupLibrary, type RailSetupTarget } from "../../../../src/redesign/screens/railSetup/RailSetupView";
import { DEMO_LISTS, DEMO_USERS, demoFace, type DemoUser } from "../../data/demo/demoData";
import { DEMO_NAV_MENU, demoNav } from "../../data/demo/demoNav";
import type { BenchScene } from "../types";
import { HERO, ROWS } from "./accueil";
import { lettre } from "./lettreScene";

/** Les pages 11, 12, 16, 17 : la barre ouverte, son menu, « Votre barre », la même pour la famille. */

function Rail({ menu = false }: { menu?: boolean }) {
  const nav = demoNav("Home", { expanded: true, heldKey: menu ? "Recommendations" : null });
  return (
    <View style={styles.fill}>
      <HomeView nav={nav} hero={HERO} rows={ROWS} palette={HERO.palette} />
      {menu ? <NavEntryMenu items={DEMO_NAV_MENU} /> : null}
    </View>
  );
}

const LIBRARIES: RailSetupLibrary[] = [
  { key: "Library_films", label: "Films", icon: "film", note: "19 titres", pinned: true },
  { key: "Library_courts", label: "Courts métrages", icon: "filmStrip", note: "9 titres", pinned: true },
  { key: "Library_series", label: "Séries", icon: "tv", note: "1 série", pinned: true },
  { key: "Library_docs", label: "Documentaires", icon: "globe", note: "12 titres", pinned: false },
];

/** Vivante : ce que l'on coche paraît aussitôt dans la barre. */
function Setup() {
  const [libraries, setLibraries] = useState(LIBRARIES);
  const nav = demoNav("Home");
  const fixed = nav.entries.filter((entry) => !entry.key.startsWith("Library_"));
  const preview = { ...nav, entries: [...fixed, ...libraries.filter((library) => library.pinned).map(({ key, label, icon }) => ({ key, label, icon }))] };
  const toggle = (key: string) => setLibraries((current) => current.map((library) => (library.key === key ? { ...library, pinned: !library.pinned } : library)));
  return <RailSetupView model={{ kind: "libraries", libraries, preview }} onTogglePin={toggle} />;
}

const FAMILY: DemoUser[] = ["malo", "ines", "theo"];

function Apply() {
  const [selected, setSelected] = useState<string[]>(["malo", "ines"]);
  const targets: RailSetupTarget[] = FAMILY.map((user) => ({
    userId: user, name: DEMO_USERS[user].name, color: null, avatarUri: demoFace(user), setupDone: user === "theo", selected: selected.includes(user),
  }));
  return <RailSetupView model={{ kind: "apply", origin: "setup", targets, busy: false }} onToggleTarget={(user) => setSelected((now) => toggleRailSetupTarget(now, user, FAMILY))} />;
}

export const CADRE: BenchScene[] = [
  lettre("navigation", "La barre, ouverte", { focus: ["nav:Home", "nav:Recommendations", "nav:Requests", "nav:Settings"], titles: DEMO_LISTS.resume, images: [demoFace("nora")], render: () => <Rail /> }),
  lettre("navigation-ranger", "Organiser la barre", { focus: "nav:menu:up", titles: DEMO_LISTS.resume, images: [demoFace("nora")], render: () => <Rail menu /> }),
  lettre("votre-barre", "Votre barre", { focus: [railSetupRowKey(0), railSetupRowKey(3), RAIL_SETUP_CONTINUE_KEY, RAIL_SETUP_SKIP_KEY], images: [demoFace("nora")], render: () => <Setup /> }),
  lettre("barre-famille", "La même barre pour la famille", { focus: [railSetupApplyTileKey(0), railSetupApplyTileKey(2)], images: FAMILY.map(demoFace), render: () => <Apply /> }),
];

const styles = StyleSheet.create({ fill: { flex: 1 } });
