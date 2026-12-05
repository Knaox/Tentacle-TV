import { useLocalSearchParams } from "expo-router";
import { QuickConnectScreen } from "@/quickConnect/QuickConnectScreen";

/** « Connecter un appareil » (connexion rapide) ; `link` : le lien d'un QR qui a ouvert l'app (`+native-intent`). */
export default function QuickConnectRoute() {
  const { link } = useLocalSearchParams<{ link?: string }>();
  return <QuickConnectScreen initialLink={typeof link === "string" ? link : undefined} />;
}
