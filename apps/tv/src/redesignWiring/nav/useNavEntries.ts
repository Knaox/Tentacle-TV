import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { RAIL_HOME_KEY, RAIL_PROFILE_KEY, RAIL_SEARCH_KEY } from "@tentacle-tv/tv-core";
import type { NavEntry, NavRailProps } from "../../redesign/nav/NavRail";
import { usePairedAccount } from "../../hooks/usePairedAccount";
import { useNavCatalog } from "./useNavCatalog";
import { useProfileSwitcher } from "./useProfileSwitcher";

/**
 * Ce que la barre propose, dans l'ordre où on la parcourt, sur le magasin
 * d'épinglage partagé avec la LG : Rechercher à part, en tête ; Accueil ; puis
 * les entrées ORGANISABLES dans l'ordre choisi, masquées retirées
 * (`useNavCatalog` — elles se remettent dans Réglages › Navigation) ; et le
 * bloc du profil : le portrait et le nom du compte, « Réglages » dessous ;
 * au-dessus, sur une TV passée aux profils (Famille), « Changer de profil ».
 */

export type NavEntries = Pick<NavRailProps, "search" | "entries" | "account" | "switcher">;

export function useNavEntries(): NavEntries {
  const { t } = useTranslation(["nav"]);
  const catalog = useNavCatalog();
  const { switcher, color } = useProfileSwitcher();
  const { name, portraitUrl } = usePairedAccount();
  const userName = name ?? "";

  return useMemo(() => {
    const entries: NavEntry[] = [{ key: RAIL_HOME_KEY, label: t("home"), icon: "home" }];
    for (const entry of catalog.entries) if (!entry.hidden) entries.push({ key: entry.key, label: entry.label, icon: entry.icon });
    return {
      search: { key: RAIL_SEARCH_KEY, label: t("search"), icon: "search" },
      entries,
      account: {
        key: RAIL_PROFILE_KEY,
        // Le nom du compte, et ce qu'on trouve derrière ; sans nom, les réglages.
        label: userName || t("preferences"),
        caption: userName ? t("railProfile") : undefined,
        icon: "settings",
        // Le portrait de qui regarde ; sans image, son initiale sur sa couleur.
        portrait: userName ? { uri: portraitUrl ?? undefined, color } : null,
      },
      switcher,
    };
  }, [t, catalog, userName, portraitUrl, switcher, color]);
}
