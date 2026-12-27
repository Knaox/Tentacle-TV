import { useEffect } from "react";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { forgetLooks } from "@/kit";
import { useAppSession } from "@/session/useAppSession";

const CHOICE = { domain: "appearance", type: "choice" } as const;
/** Ce que l'app porte tant que personne n'a rien choisi. */
const DEFAULT = "ink:blend";

/** Le thème et la façon dont les couleurs affichées ont été calculées. */
let worn = DEFAULT;

/**
 * Le thème suit QUI est ouvert. Les premières couleurs se demandent au lancement, avant que la session soit connue : elles sont
 * celles d'Encre. Le profil su, ou changé, tout se redemande ; s'il n'a rien choisi, rien ne se refait. Ne dessine rien.
 */
export function ProfileTheme() {
  const { mode } = useAppSession();
  const { data } = useCoreQuery(mode === null ? null : CHOICE);
  const chosen = data ? `${data.theme.ready ?? data.theme.code}:${data.filmMode}` : null;
  useEffect(() => {
    if (chosen === null || chosen === worn) return;
    worn = chosen;
    forgetLooks();
  }, [chosen]);
  return null;
}
