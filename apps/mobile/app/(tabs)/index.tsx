import { BesideColumn } from "@/kit/shell/BesideColumn";
import { HomeScreen } from "@/screens/HomeScreen";
import { OfflineLibraryScreen } from "@/offline/library/OfflineLibraryScreen";
import { useOfflineMode } from "@/offline/useOfflineMode";

/** L'onglet Accueil : le serveur en ligne, ce qui est sur l'appareil hors ligne. */
export default function HomeRoute() {
  const offline = useOfflineMode();
  // L'accueil hors ligne n'est pas refait : il se pose à côté de la colonne d'iPad, l'autre passe dessous.
  return offline ? <BesideColumn options={BESIDE} root><OfflineLibraryScreen /></BesideColumn> : <HomeScreen />;
}

const BESIDE = {} as const;
