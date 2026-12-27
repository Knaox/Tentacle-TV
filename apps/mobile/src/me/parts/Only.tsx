import type { ReactNode } from "react";
import { Redirect } from "expo-router";
import { useHere } from "../useHere";

interface OnlyProps {
  /** L'entrée de « Moi » qui mène à cette page. */
  entry?: string;
  /** Ou ce que la page sait d'elle-même. */
  served?: boolean;
  children: ReactNode;
}

/** Une page que cette session n'a pas (un compte simple, un profil, un Jellyfin direct) ne s'ouvre pas non plus par un lien : retour à « Moi ». */
export function Only({ entry, served = true, children }: OnlyProps) {
  const { here, has } = useHere();
  if (here && (!served || (entry !== undefined && !has(entry)))) return <Redirect href="/profile" />;
  return children;
}
