import type { ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { AccountAccessOverlay } from "../../../src/redesign/screens/overlays/AccountAccessOverlay";
import { BootView } from "../../../src/redesign/screens/overlays/BootView";
import { EngineDownOverlay } from "../../../src/redesign/screens/overlays/EngineDownOverlay";
import { MigrationOverlay } from "../../../src/redesign/screens/overlays/MigrationOverlay";
import { NoteStack } from "../../../src/redesign/screens/overlays/NoteStack";
import { NoticeToast } from "../../../src/redesign/screens/overlays/NoticeToast";
import { OfflineOverlay } from "../../../src/redesign/screens/overlays/OfflineOverlay";
import { ScreenErrorView } from "../../../src/redesign/screens/overlays/ScreenErrorView";
import { ScreenSkeleton } from "../../../src/redesign/screens/overlays/ScreenSkeleton";
import type { BenchData } from "../data/benchData";
import { ADMIN_MESSAGES, BLOCKED_ACCOUNT, MIGRATING, MIGRATION_FAILED, NOTICES } from "../data/overlayModels";
import { navOf } from "../data/screenModels";
import { HOME_SCENES } from "./homeScenes";
import type { BenchScene } from "./types";

/**
 * Ce qui s'affiche par-dessus les écrans : hors ligne, jumelage expiré,
 * messages de l'administrateur — posés sur l'accueil RÉEL, comme dans
 * l'app — puis ce qui remplace un écran : son erreur, son chargement, et le
 * démarrage de l'application.
 */

/** L'accueil du compte, tel que le montre sa propre scène. */
function OverHome({ data, children }: { data: BenchData; children: ReactNode }) {
  const home = HOME_SCENES.find((scene) => scene.id === "accueil/defaut");
  return (
    <View style={styles.fill}>
      {home?.render(data)}
      {children}
    </View>
  );
}

const firstLibrary = (data: BenchData) => data.snapshot.libraries.find((lib) => lib.collectionType === "movies") ?? data.snapshot.libraries[0];

export const OVERLAY_SCENES: BenchScene[] = [
  {
    // Le moteur Rust n'a pas démarré : la page des pannes, un seul geste, et le code du support.
    id: "surimpressions/moteur-en-panne",
    group: "Surimpressions",
    label: "Moteur en panne (bloquant)",
    focusKeys: ["engine:retry"],
    settleMs: 1700,
    render: (data) => (
      <OverHome data={data}>
        <EngineDownOverlay cause="storage" />
      </OverHome>
    ),
  },
  {
    id: "surimpressions/hors-ligne",
    group: "Surimpressions",
    label: "Hors ligne (bloquant)",
    focusKeys: ["offline:retry", "offline:unpair"],
    settleMs: 1700,
    render: (data) => (
      <OverHome data={data}>
        <OfflineOverlay />
      </OverHome>
    ),
  },
  {
    // Le premier appui de « Déjumeler cet appareil » : la pilule armée et la
    // ligne qui dit ce que fera le second.
    id: "surimpressions/hors-ligne-dejumeler",
    group: "Surimpressions",
    label: "Hors ligne · déjumeler armé",
    focusKeys: ["offline:unpair"],
    settleMs: 1700,
    render: (data) => (
      <OverHome data={data}>
        <OfflineOverlay initialArmed />
      </OverHome>
    ),
  },
  {
    id: "surimpressions/jumelage-expire",
    group: "Surimpressions",
    label: "Bandeau « jumelage expiré »",
    focusKeys: ["hero:primary"],
    settleMs: 1700,
    render: (data) => (
      <OverHome data={data}>
        <NoteStack messages={[]} pairingExpired />
      </OverHome>
    ),
  },
  {
    id: "surimpressions/messages",
    group: "Surimpressions",
    label: "Messages de l'administrateur",
    focusKeys: ["hero:primary"],
    settleMs: 1700,
    render: (data) => (
      <OverHome data={data}>
        <NoteStack messages={ADMIN_MESSAGES} pairingExpired={false} />
      </OverHome>
    ),
  },
  {
    // Les deux en même temps : l'avis du jumelage se pose sous les messages.
    id: "surimpressions/bandeau-et-messages",
    group: "Surimpressions",
    label: "Bandeau et messages ensemble",
    focusKeys: ["hero:primary"],
    settleMs: 1700,
    render: (data) => (
      <OverHome data={data}>
        <NoteStack messages={ADMIN_MESSAGES} pairingExpired />
      </OverHome>
    ),
  },
  {
    id: "surimpressions/avis",
    group: "Surimpressions",
    label: "Avis bref d'un geste",
    focusKeys: ["hero:primary"],
    settleMs: 1700,
    render: (data) => (
      <OverHome data={data}>
        <NoticeToast notice={NOTICES[0]} />
      </OverHome>
    ),
  },
  {
    id: "surimpressions/compte-bloque",
    group: "Surimpressions",
    label: "Compte hors plage horaire",
    focusKeys: ["access:switchProfile", "access:unpair"],
    render: () => <AccountAccessOverlay view={BLOCKED_ACCOUNT} actions={["switchProfile", "unpair"]} />,
  },
  {
    id: "surimpressions/migration",
    group: "Surimpressions",
    label: "La base du serveur change de moteur",
    render: () => <MigrationOverlay view={MIGRATING} />,
  },
  {
    id: "surimpressions/migration-echec",
    group: "Surimpressions",
    label: "La migration a échoué",
    render: () => <MigrationOverlay view={MIGRATION_FAILED} />,
  },
  {
    id: "surimpressions/erreur-ecran",
    group: "Surimpressions",
    label: "Erreur d'écran",
    focusKeys: ["screenError:retry", "screenError:back"],
    render: () => <ScreenErrorView onBack={() => undefined} />,
  },
  {
    id: "surimpressions/demarrage",
    group: "Surimpressions",
    label: "Démarrage",
    render: () => <BootView />,
  },
  {
    id: "surimpressions/chargement-ecran",
    group: "Surimpressions",
    label: "Chargement d'un écran (squelette)",
    render: (data) => {
      const library = firstLibrary(data);
      return <ScreenSkeleton nav={navOf(data, library ? `Library_${library.id}` : "Home")} />;
    },
  },
];

const styles = StyleSheet.create({
  fill: { flex: 1 },
});
