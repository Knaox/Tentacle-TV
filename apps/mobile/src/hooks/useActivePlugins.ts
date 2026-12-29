import { useQuery } from "@tanstack/react-query";
import { useServerUrl } from "@/providers/ServerUrlContext";
import { useAppSession } from "@/session/useAppSession";

/**
 * La liste BRUTE des extensions (`/api/plugins/active`), pour les pages d'Octave qui lisent encore leur contrat `music` en
 * TypeScript. Tout le reste de l'app prend celle du moteur (`useExtensionList`) ; ce fichier part avec elles.
 */
export function useActivePlugins() {
  const { serverUrl } = useServerUrl();
  const { token } = useAppSession();
  return useQuery({
    queryKey: ["plugins", "active", serverUrl],
    queryFn: async (): Promise<unknown[]> => {
      const res = await fetch(`${serverUrl}/api/plugins/active`, { headers: { Authorization: `Bearer ${token}` } });
      // Un serveur à terre (son mandataire répond pour lui) n'a pas dit qu'il n'avait aucune extension.
      if (res.status >= 500) throw Object.assign(new Error(`plugins_active ${res.status}`), { status: res.status });
      if (!res.ok) return [];
      return (await res.json()) as unknown[];
    },
    enabled: !!serverUrl && !!token,
    staleTime: 5 * 60_000,
  });
}
