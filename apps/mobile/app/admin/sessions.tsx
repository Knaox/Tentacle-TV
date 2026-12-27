import { Redirect } from "expo-router";
import { useIsAdmin } from "@/hooks/useIsAdmin";
import { SessionsScreen } from "@/me/sessions/SessionsScreen";

/** Le serveur refuse ces routes à qui n'administre pas ; la page, elle, ne s'ouvre même pas (lien profond, historique). */
export default function AdminSessionsRoute() {
  return useIsAdmin() ? <SessionsScreen /> : <Redirect href="/" />;
}
