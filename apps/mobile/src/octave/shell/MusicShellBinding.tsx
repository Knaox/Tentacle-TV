/**
 * Octave (mobile) — ce que le mode musique DIT à la coquille de l'app (`kit/shell`) : ses onglets, et sa colonne sur
 * tablette. « Hors ligne » n'y est qu'avec le droit du compte de l'appareil, un point pendant que des titres partent.
 * L'onglet d'origine reste allumé sur une page empilée. Le mini-lecteur, lui, est de l'app (`../player/MusicHost`).
 */

import { useCallback, useEffect, useMemo, type ReactNode } from "react";
import { usePathname, useRouter, type Href } from "expo-router";
import { useTranslation } from "react-i18next";
import { octavePaths, type OctaveTab } from "@tentacle-tv/shared/octave/mode";
import { Icon, type IconName } from "@/kit/icons/Icon";
import { ColumnRow } from "@/kit/shell/column/ColumnRow";
import type { ColumnItem, ColumnSection } from "@/kit/shell/column/SideColumn";
import { setShell, tabAgain } from "@/kit/shell/shellStore";
import type { ShellTab } from "@/kit/shell/shellTypes";
import { MyFace } from "@/kit/shell/useFilmTabs";
import { octaveScreen } from "../registry/octaveRegistry";
import { OctaveThemeScope } from "../theme/OctaveThemeScope";
import { OCTAVE_NAV_ITEMS, OCTAVE_PILL_ITEMS } from "./octaveNavItems";
import { visibleNavItems } from "./offlineNavRule";
import { useOctaveTab } from "./useOctaveTab";
import { useOfflineTab } from "./useOfflineTab";

const GLYPH: Record<OctaveTab, [IconName, IconName]> = {
  home: ["house-regular", "house-fill"],
  search: ["magnifying_glass-regular", "magnifying_glass-fill"],
  library: ["books-regular", "books-fill"],
  offline: ["arrow_line_down-regular", "arrow_line_down-regular"],
};

const glyph = ([rest, on]: [IconName, IconName], lit: "key" | "ink") => (active: boolean, size: number): ReactNode => (
  <Icon name={active ? on : rest} size={size} tone={active ? lit : "ink2"} />
);

/** À monter DANS les fournisseurs d'Octave (droits, cache). */
export function MusicShellBinding() {
  const { t } = useTranslation("music");
  const { active, stacked, go } = useOctaveTab();
  const router = useRouter();
  const pathname = usePathname();
  const offlineTab = useOfflineTab();

  const press = useCallback((tab: OctaveTab) => () => {
    if (tab === active && !stacked) tabAgain();
    go(tab);
  }, [active, stacked, go]);

  const tabs = useMemo<ShellTab[]>(() => visibleNavItems(OCTAVE_PILL_ITEMS, offlineTab.shown).map(({ tab, labelKey }) => {
    const busy = tab === "offline" && offlineTab.running;
    return {
      key: tab, label: t(labelKey), icon: glyph(GLYPH[tab], "key"), busy,
      spokenLabel: busy ? t("nav.offlineBusy") : undefined, onPress: press(tab),
    };
  }), [offlineTab.shown, offlineTab.running, t, press]);

  const sections = useMemo<ColumnSection[]>(() => {
    const open = (path: string) => () => { if (pathname !== path) router.push(path as Href); };
    const main = visibleNavItems(OCTAVE_NAV_ITEMS, offlineTab.shown).map(({ tab, labelKey }): ColumnItem => {
      const busy = tab === "offline" && offlineTab.running;
      return {
        key: tab, label: t(labelKey), icon: glyph(GLYPH[tab], "ink"), busy, spokenLabel: busy ? t("nav.offlineBusy") : undefined,
        on: tab === active && pathname !== octavePaths.account && (tab !== "library" || pathname === octavePaths.library), onPress: press(tab),
      };
    });
    // Un raccourci n'existe que si l'écran qu'il ouvre est branché.
    const lists: ColumnItem[] = [
      { key: "liked", label: t("nav.liked"), icon: glyph(["heart-regular", "heart-fill"], "ink"), on: pathname === octavePaths.liked, onPress: open(octavePaths.liked) },
      { key: "playlists", label: t("nav.playlists"), icon: glyph(["playlist-regular", "playlist-fill"], "ink"), on: pathname === octavePaths.playlists, onPress: open(octavePaths.playlists) },
    ].filter(({ key }) => octaveScreen(key as "liked" | "playlists") !== null);
    return [{ key: "main", items: main }, { key: "lists", title: t("nav.yourPlaylists"), items: lists }];
  }, [offlineTab.shown, offlineTab.running, active, pathname, t, press, router]);

  const foot = useCallback((thin: boolean) => <MusicFoot thin={thin} />, []);

  useEffect(() => {
    setShell({
      music: {
        tabs: {
          tabs, active: active === "search" ? "" : active, openSearch: press("search"),
          searchLabel: t("nav.search"), searchHint: t("search.placeholder"), searchOn: active === "search", searching: pathname === octavePaths.search,
        },
        column: { sections, foot },
        Appearance: OctaveThemeScope,
      },
    });
  }, [tabs, active, pathname, press, t, sections, foot]);
  useEffect(() => () => setShell({ music: null }), []);
  return null;
}

function MusicFoot({ thin }: { thin: boolean }) {
  const { t } = useTranslation("octaveShell");
  const router = useRouter();
  const pathname = usePathname();
  const go = () => { if (pathname !== octavePaths.account) router.push(octavePaths.account as Href); };
  return <ColumnRow thin={thin} label={t("account.open")} icon={(on, size) => <MyFace active={on} size={size + 12} />} on={pathname === octavePaths.account} onPress={go} />;
}
