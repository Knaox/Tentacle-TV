import { QuickConnectScreen } from "@/quickConnect/QuickConnectScreen";
import { useAppSession } from "@/session/useAppSession";

/**
 * « Connexion rapide » d'un appareil connecté. Sans session, la garde mène à celle de l'entrée (`AuthRedirect`) : rien ne
 * se montre d'ici là, et le lien du QR code qui a ouvert l'app l'attend encore.
 */
export default function QuickConnectRoute() {
  return useAppSession().mode === null ? null : <QuickConnectScreen />;
}
